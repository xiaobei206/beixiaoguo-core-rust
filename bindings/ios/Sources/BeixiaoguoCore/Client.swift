import Foundation
import BeixiaoguoCoreC

internal protocol ClientBridge {
    func call(handle: UInt64, operation: String, argumentsJSON: String) throws -> String
    func close(handle: UInt64, graceMillis: UInt32) throws -> String
}

private func takeCoreString(_ raw: UnsafeMutablePointer<CChar>?) throws -> String {
    guard let raw else {
        throw BeixiaoguoCoreError(code: "invalid_response", message: "Core returned a null response pointer.")
    }
    defer { bxg_free_string(raw) }
    return String(cString: raw)
}

private final class NativeClientBridge: ClientBridge {
    func call(handle: UInt64, operation: String, argumentsJSON: String) throws -> String {
        let operationBytes = Array(operation.utf8)
        let argumentsData = Data(argumentsJSON.utf8)
        let raw = operationBytes.withUnsafeBufferPointer { operationBuffer in
            argumentsData.withUnsafeBytes { argumentBuffer in
                bxg_client_call_json(
                    handle,
                    operationBuffer.baseAddress,
                    operationBuffer.count,
                    argumentBuffer.bindMemory(to: UInt8.self).baseAddress,
                    argumentBuffer.count
                )
            }
        }
        return try takeCoreString(raw)
    }

    func close(handle: UInt64, graceMillis: UInt32) throws -> String {
        try takeCoreString(bxg_client_close(handle, graceMillis))
    }
}

public struct BeixiaoguoCoreError: Error, CustomStringConvertible {
    public let code: String
    public let message: String
    public var description: String { "\(code): \(message)" }
}


public struct BeixiaoguoHostCallbacks {
    public let exchange: (String) throws -> String
    public let sign: ((String) throws -> String)?
    public let registrationEncode: ((String) throws -> String)?
    public let cancelAll: () -> Void
    public let close: () -> Void

    public init(
        exchange: @escaping (String) throws -> String,
        sign: ((String) throws -> String)? = nil,
        registrationEncode: ((String) throws -> String)? = nil,
        cancelAll: @escaping () -> Void = {},
        close: @escaping () -> Void = {}
    ) {
        self.exchange = exchange
        self.sign = sign
        self.registrationEncode = registrationEncode
        self.cancelAll = cancelAll
        self.close = close
    }
}

private final class SwiftHostContext {
    let callbacks: BeixiaoguoHostCallbacks
    init(_ callbacks: BeixiaoguoHostCallbacks) { self.callbacks = callbacks }
}

private func swiftHostContext(_ opaque: UnsafeMutableRawPointer?) -> SwiftHostContext? {
    guard let opaque else { return nil }
    return Unmanaged<SwiftHostContext>.fromOpaque(opaque).takeUnretainedValue()
}

private func swiftInvokeHostJSON(
    _ opaque: UnsafeMutableRawPointer?,
    _ input: UnsafePointer<UInt8>?,
    _ inputLength: Int,
    _ output: UnsafeMutablePointer<UInt8>?,
    _ outputCapacity: Int,
    _ outputLength: UnsafeMutablePointer<Int>?,
    _ invoke: (SwiftHostContext, String) throws -> String
) -> Int32 {
    guard let context = swiftHostContext(opaque),
          let input, inputLength >= 0, inputLength <= 3 * 1024 * 1024,
          let output, let outputLength, outputCapacity > 0,
          outputCapacity <= 12 * 1024 * 1024 else { return 4 }
    let inputBytes = UnsafeBufferPointer(start: input, count: inputLength)
    guard let json = String(bytes: inputBytes, encoding: .utf8) else { return 6 }
    do {
        let result = try invoke(context, json)
        let bytes = Array(result.utf8)
        guard bytes.count <= outputCapacity, bytes.count <= 12 * 1024 * 1024 else { return 4 }
        if !bytes.isEmpty {
            bytes.withUnsafeBufferPointer { source in
                if let base = source.baseAddress {
                    output.update(from: base, count: bytes.count)
                }
            }
        }
        outputLength.pointee = bytes.count
        return 0
    } catch {
        return 6
    }
}

@_cdecl("bxg_swift_host_exchange")
private func bxgSwiftHostExchange(
    _ context: UnsafeMutableRawPointer?, _ input: UnsafePointer<UInt8>?, _ inputLength: Int,
    _ output: UnsafeMutablePointer<UInt8>?, _ outputCapacity: Int,
    _ outputLength: UnsafeMutablePointer<Int>?
) -> Int32 {
    swiftInvokeHostJSON(context, input, inputLength, output, outputCapacity, outputLength) {
        try $0.callbacks.exchange($1)
    }
}
@_cdecl("bxg_swift_host_sign")
private func bxgSwiftHostSign(
    _ context: UnsafeMutableRawPointer?, _ input: UnsafePointer<UInt8>?, _ inputLength: Int,
    _ output: UnsafeMutablePointer<UInt8>?, _ outputCapacity: Int,
    _ outputLength: UnsafeMutablePointer<Int>?
) -> Int32 {
    swiftInvokeHostJSON(context, input, inputLength, output, outputCapacity, outputLength) {
        guard let sign = $0.callbacks.sign else {
            throw BeixiaoguoCoreError(code: "signer_unavailable", message: "No host signing override is configured.")
        }
        return try sign($1)
    }
}
@_cdecl("bxg_swift_host_registration")
private func bxgSwiftHostRegistration(
    _ context: UnsafeMutableRawPointer?, _ input: UnsafePointer<UInt8>?, _ inputLength: Int,
    _ output: UnsafeMutablePointer<UInt8>?, _ outputCapacity: Int,
    _ outputLength: UnsafeMutablePointer<Int>?
) -> Int32 {
    guard let hostContext = swiftHostContext(context) else { return 6 }
    guard let registrationEncode = hostContext.callbacks.registrationEncode else { return 1 }
    return swiftInvokeHostJSON(context, input, inputLength, output, outputCapacity, outputLength) { _, inputJSON in
        try registrationEncode(inputJSON)
    }
}
@_cdecl("bxg_swift_host_cancel")
private func bxgSwiftHostCancel(_ opaque: UnsafeMutableRawPointer?) {
    swiftHostContext(opaque)?.callbacks.cancelAll()
}
@_cdecl("bxg_swift_host_close")
private func bxgSwiftHostClose(_ opaque: UnsafeMutableRawPointer?) {
    guard let opaque else { return }
    let context = Unmanaged<SwiftHostContext>.fromOpaque(opaque).takeRetainedValue()
    context.callbacks.close()
}

public final class BeixiaoguoClient {
    public static let abiVersion: UInt32 = 1
    private let condition = NSCondition()
    private let bridge: ClientBridge
    private var handle: UInt64 = 0
    private var activeCalls = 0
    private var closing = false

    public convenience init(
        deviceJSON: String,
        profileJSON: String = "",
        hostCallbacks: BeixiaoguoHostCallbacks? = nil
    ) throws {
        let encodedDevice = Array(deviceJSON.utf8)
        let encodedProfile = Array(profileJSON.utf8)
        let raw: UnsafeMutablePointer<CChar>?
        if let hostCallbacks {
            let context = SwiftHostContext(hostCallbacks)
            let opaque = Unmanaged.passRetained(context).toOpaque()
            var callbacks = BxgHostCallbacks(
                abi_version: UInt32(BXG_HOST_CALLBACKS_ABI_VERSION),
                struct_size: MemoryLayout<BxgHostCallbacks>.size,
                context: opaque,
                exchange: bxgSwiftHostExchange,
                sign: hostCallbacks.sign == nil ? nil : bxgSwiftHostSign,
                registration_encode: hostCallbacks.registrationEncode == nil ? nil : bxgSwiftHostRegistration,
                cancel_all: bxgSwiftHostCancel,
                close: bxgSwiftHostClose
            )
            raw = encodedDevice.withUnsafeBufferPointer { device in
                encodedProfile.withUnsafeBufferPointer { profile in
                    withUnsafePointer(to: &callbacks) { callbackPointer in
                        bxg_client_create_json_with_host(
                            device.baseAddress, device.count,
                            profile.baseAddress, profile.count,
                            callbackPointer
                        )
                    }
                }
            }
        } else {
            raw = encodedDevice.withUnsafeBufferPointer { device in
                encodedProfile.withUnsafeBufferPointer { profile in
                    bxg_client_create_json(device.baseAddress, device.count, profile.baseAddress, profile.count)
                }
            }
        }
        let rawText = try Self.takeString(raw)
        let result: String
        do {
            result = try Self.unwrapEnvelope(rawText)
        } catch {
            Self.closeLeakedHandle(in: rawText)
            throw error
        }

        let object: [String: Any]
        do {
            guard let data = result.data(using: .utf8),
                  let parsed = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                throw BeixiaoguoCoreError(code: "invalid_handle", message: "Core returned an invalid client handle.")
            }
            object = parsed
        } catch {
            Self.closeLeakedHandle(in: result)
            throw error
        }
        guard let value = object["handle"] as? NSNumber, value.uint64Value > 0 else {
            Self.closeLeakedHandle(in: result)
            throw BeixiaoguoCoreError(code: "invalid_handle", message: "Core returned an invalid client handle.")
        }
        self.init(handle: value.uint64Value, bridge: NativeClientBridge())
    }

    internal init(handle: UInt64, bridge: ClientBridge) {
        self.handle = handle
        self.bridge = bridge
    }

    deinit {
        condition.lock()
        let oldHandle = handle
        handle = 0
        condition.unlock()
        if oldHandle != 0 {
            _ = try? bridge.close(handle: oldHandle, graceMillis: 0)
        }
    }

    private static func takeString(_ raw: UnsafeMutablePointer<CChar>?) throws -> String {
        try takeCoreString(raw)
    }

    private static func unwrapEnvelope(_ raw: UnsafeMutablePointer<CChar>?) throws -> String {
        try unwrapEnvelope(takeString(raw))
    }

    /// Best-effort cleanup if Core created a handle but its create JSON cannot
    /// be decoded. Only a positive integer "handle" is ever acted on.
    private static func closeLeakedHandle(in text: String) {
        guard let key = text.range(of: "\"handle\"") else { return }
        let tail = text[key.upperBound...]
        guard let colon = tail.firstIndex(of: ":") else { return }
        let digitsStart = tail.index(after: colon)
        let candidate = tail[digitsStart...].drop(while: { $0.isWhitespace })
        let digits = String(candidate.prefix(while: { $0 >= "0" && $0 <= "9" }))
        guard let handle = UInt64(digits), handle > 0 else { return }
        _ = try? NativeClientBridge().close(handle: handle, graceMillis: 0)
    }

    private static func unwrapEnvelope(_ text: String) throws -> String {
        guard let data = text.data(using: .utf8),
              let envelope = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let ok = envelope["ok"] as? Bool else {
            throw BeixiaoguoCoreError(code: "invalid_response", message: "Core returned a malformed response envelope.")
        }
        if !ok {
            let error = envelope["error"] as? [String: Any]
            throw BeixiaoguoCoreError(
                code: error?["code"] as? String ?? "unknown_error",
                message: error?["message"] as? String ?? "Core call failed."
            )
        }
        guard let value = envelope["result"] else { return "" }
        if let value = value as? String { return value }
        let result = try JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed, .sortedKeys])
        return String(data: result, encoding: .utf8) ?? ""
    }

    private func call(_ operation: String, _ arguments: [String: Any] = [:]) throws -> String {
        let argumentsData = try JSONSerialization.data(withJSONObject: arguments, options: [.sortedKeys])
        guard let argumentsJSON = String(data: argumentsData, encoding: .utf8) else {
            throw BeixiaoguoCoreError(code: "serialization_error", message: "Operation arguments could not be encoded.")
        }

        condition.lock()
        guard handle != 0 && !closing else {
            condition.unlock()
            throw BeixiaoguoCoreError(code: "closed", message: "Client is closed.")
        }
        let activeHandle = handle
        activeCalls += 1
        condition.unlock()

        defer {
            condition.lock()
            activeCalls -= 1
            if activeCalls == 0 { condition.broadcast() }
            condition.unlock()
        }

        let raw = try bridge.call(handle: activeHandle, operation: operation, argumentsJSON: argumentsJSON)
        guard let data = raw.data(using: .utf8),
              let envelope = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let ok = envelope["ok"] as? Bool else {
            throw BeixiaoguoCoreError(code: "invalid_response", message: "Core returned a malformed response envelope.")
        }
        if !ok {
            let error = envelope["error"] as? [String: Any]
            throw BeixiaoguoCoreError(
                code: error?["code"] as? String ?? "unknown_error",
                message: error?["message"] as? String ?? "Core call failed."
            )
        }
        guard let value = envelope["result"] else { return "" }
        if let value = value as? String { return value }
        let result = try JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed, .sortedKeys])
        return String(data: result, encoding: .utf8) ?? ""
    }

    private func callRaw(_ operation: String, argumentsJSON: String) throws -> String {
        guard let argumentsData = argumentsJSON.data(using: .utf8),
              let parsed = try? JSONSerialization.jsonObject(with: argumentsData),
              let arguments = parsed as? [String: Any] else {
            throw BeixiaoguoCoreError(
                code: "invalid_argument",
                message: "Operation arguments must be a valid JSON object."
            )
        }
        return try call(operation, arguments)
    }

    public func planDualSourceSearch(requestJSON: String) throws -> String {
        try callRaw("PlanDualSourceSearch", argumentsJSON: requestJSON)
    }

    public func recordSearchSourceResult(sourceID: String, success: Bool, nowMS: UInt64? = nil) throws -> String {
        var arguments: [String: Any] = ["source_id": sourceID, "success": success]
        if let nowMS { arguments["now_ms"] = NSNumber(value: nowMS) }
        return try call("RecordSearchSourceResult", arguments)
    }

    public func mergeSearchSuggestions(requestJSON: String) throws -> String {
        try callRaw("MergeSearchSuggestions", argumentsJSON: requestJSON)
    }

    public func filterForYouFeed(requestJSON: String) throws -> String {
        try callRaw("FilterForYouFeed", argumentsJSON: requestJSON)
    }

    public func selectCdnEndpoint(requestJSON: String) throws -> String {
        try callRaw("SelectCdnEndpoint", argumentsJSON: requestJSON)
    }

    public func plan1080pPrewarm(requestJSON: String) throws -> String {
        try callRaw("Plan1080pPrewarm", argumentsJSON: requestJSON)
    }

    public func mergeDanmakuPool(requestJSON: String) throws -> String {
        try callRaw("MergeDanmakuPool", argumentsJSON: requestJSON)
    }

    public func searchCatalog(query: String, cursor: String, pageSize: Int32) throws -> String {
        try call("SearchCatalog", ["query": query, "cursor": cursor, "pageSize": pageSize])
    }
    public func searchCatalogWithOptions(optionsJSON: String) throws -> String {
        try call("SearchCatalogWithOptions", ["optionsJSON": optionsJSON])
    }
    public func searchSuggestions(prefix: String) throws -> String { try call("SearchSuggestions", ["prefix": prefix]) }
    public func searchCues() throws -> String { try call("SearchCues") }
    public func hotSearch() throws -> String { try call("HotSearch") }
    public func seriesBatch(seriesIDsJSON: String) throws -> String { try call("SeriesBatch", ["seriesIDsJSON": seriesIDsJSON]) }
    public func seriesRecommendations(seriesID: String) throws -> String { try call("SeriesRecommendations", ["seriesID": seriesID]) }
    public func seriesSeasons(seriesID: String) throws -> String { try call("SeriesSeasons", ["seriesID": seriesID]) }
    public func shortRank(content: String, board: String, cursor: String) throws -> String {
        try call("ShortRank", ["content": content, "board": board, "cursor": cursor])
    }
    public func newReleases(date: String, cursor: String) throws -> String {
        try call("NewReleases", ["date": date, "cursor": cursor])
    }
    public func person(userID: String) throws -> String { try call("Person", ["userID": userID]) }
    public func personWorks(userID: String, cursor: String) throws -> String {
        try call("PersonWorks", ["userID": userID, "cursor": cursor])
    }
    public func shortFilterPanel(genre: String) throws -> String { try call("ShortFilterPanel", ["genre": genre]) }
    public func shortFilter(selectionsJSON: String, cursor: String) throws -> String {
        try call("ShortFilter", ["selectionsJSON": selectionsJSON, "cursor": cursor])
    }
    public func catalogCategories(categoryID: String) throws -> String { try call("CatalogCategories", ["categoryID": categoryID]) }
    public func catalogCategoryLanding(categoryID: String, tab: String, filtersJSON: String, cursor: String) throws -> String {
        try call("CatalogCategoryLanding", ["categoryID": categoryID, "tab": tab, "filtersJSON": filtersJSON, "cursor": cursor])
    }
    public func discoverCatalog(channel: String, cursor: String) throws -> String {
        try call("DiscoverCatalog", ["channel": channel, "cursor": cursor])
    }
    public func catalogRankGroups() throws -> String { try call("CatalogRankGroups") }
    public func catalogRankRows(cellID: String, offset: Int32) throws -> String {
        try call("CatalogRankRows", ["cellID": cellID, "offset": offset])
    }
    public func getSeriesDetail(seriesID: String) throws -> String { try call("GetSeriesDetail", ["seriesID": seriesID]) }
    public func listDanmaku(seriesID: String, episodeID: String, cursor: String, startMS: Int64, pageSize: Int32) throws -> String {
        try call("ListDanmaku", ["seriesID": seriesID, "episodeID": episodeID, "cursor": cursor, "startMS": startMS, "pageSize": pageSize])
    }
    public func catalogAlbum(albumID: String) throws -> String { try call("CatalogAlbum", ["albumID": albumID]) }
    public func ensureActiveDevice() throws -> String { try call("EnsureActiveDevice") }
    public func resolvePlayback(episodeID: String, optionsJSON: String) throws -> String {
        try call("ResolvePlayback", ["episodeID": episodeID, "optionsJSON": optionsJSON])
    }
    /// Starts a loopback-only proxy. Keep its X-BXG-Capability header native-only.
    public func startMediaProxy(url: String) throws -> String {
        try call("StartMediaProxy", ["url": url])
    }
    public func stopMediaProxy() throws -> String { try call("StopMediaProxy") }
    public func mediaProxyStatus() throws -> String { try call("GetMediaProxyStatus") }
    /// Registers a concurrent stream on the resident loopback proxy. Keep X-BXG-Capability native-only.
    public func registerMediaProxyStream(url: String) throws -> String {
        try call("RegisterMediaProxyStream", ["url": url])
    }
    public func unregisterMediaProxyStream(streamID: String) throws -> String {
        try call("UnregisterMediaProxyStream", ["stream_id": streamID])
    }
    public func resetProfile() throws -> String { try call("ResetProfile") }
    public func replaceDeviceProfile() throws -> String { try call("ReplaceDeviceProfile") }
    public func profileJSON() throws -> String { try call("ProfileJSON") }
    public func validateUpdateManifest(_ manifestJSON: String) throws -> String {
        try call("ValidateUpdateManifest", ["manifest_json": manifestJSON])
    }
    public func verifyUpdateAsset(
        manifestJSON: String,
        platform: String,
        architecture: String,
        actualSHA256: String,
        actualSizeBytes: UInt64,
        actualCoreVersion: String,
        actualABIVersion: UInt32 = BeixiaoguoClient.abiVersion
    ) throws -> String {
        try call("VerifyUpdateAsset", [
            "manifest_json": manifestJSON,
            "platform": platform,
            "architecture": architecture,
            "actual_sha256": actualSHA256,
            "actual_size_bytes": actualSizeBytes,
            "actual_core_version": actualCoreVersion,
            "actual_abi_version": actualABIVersion
        ])
    }

    public func setOperationTimeoutMillis(_ milliseconds: Int64) throws {
        _ = try call("SetOperationTimeoutMillis", ["milliseconds": milliseconds])
    }

    public func cancel() throws { _ = try call("Cancel") }

    public func close(graceMillis: UInt32 = 5_000) throws {
        let effectiveGraceMillis = min(graceMillis, 30_000)
        let graceNanos = UInt64(effectiveGraceMillis) * 1_000_000
        let closeDeadlineNanos = DispatchTime.now().uptimeNanoseconds &+ graceNanos

        condition.lock()
        if handle == 0 {
            while closing { condition.wait() }
            condition.unlock()
            return
        }
        closing = true
        let oldHandle = handle
        handle = 0
        condition.unlock()

        var cancellationFailure: Error?
        do {
            let raw = try bridge.call(handle: oldHandle, operation: "Cancel", argumentsJSON: "{}")
            _ = try Self.unwrapEnvelope(raw)
        } catch {
            cancellationFailure = error
        }

        condition.lock()
        while activeCalls > 0 {
            let now = DispatchTime.now().uptimeNanoseconds
            if now >= closeDeadlineNanos { break }
            let remainingSeconds = Double(closeDeadlineNanos - now) / 1_000_000_000
            if !condition.wait(until: Date(timeIntervalSinceNow: remainingSeconds)) {
                break
            }
        }
        let operationsDrained = activeCalls == 0
        condition.unlock()

        let now = DispatchTime.now().uptimeNanoseconds
        let remainingNanos = closeDeadlineNanos > now ? closeDeadlineNanos - now : 0
        let remainingGraceMillis = UInt32(
            min(remainingNanos / 1_000_000, UInt64(effectiveGraceMillis))
        )
        var closeFailure: Error?
        do {
            let raw = try bridge.close(handle: oldHandle, graceMillis: remainingGraceMillis)
            _ = try Self.unwrapEnvelope(raw)
        } catch {
            closeFailure = error
        }

        condition.lock()
        closing = false
        condition.broadcast()
        condition.unlock()

        if let closeFailure { throw closeFailure }
        if let cancellationFailure { throw cancellationFailure }
        if !operationsDrained {
            throw BeixiaoguoCoreError(
                code: "close_timeout",
                message: "The client closed, but active calls did not drain before the grace deadline."
            )
        }
    }
}
