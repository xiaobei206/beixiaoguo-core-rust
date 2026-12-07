import Foundation
import BeixiaoguoCoreC

public struct BeixiaoguoCoreError: Error, CustomStringConvertible {
    public let code: String
    public let message: String
    public var description: String { "\(code): \(message)" }
}

public final class BeixiaoguoClient {
    public static let abiVersion: UInt32 = 1
    private let lock = NSLock()
    private var handle: UInt64 = 0

    public convenience init(deviceJSON: String, profileJSON: String = "") throws {
        let encodedDevice = Array(deviceJSON.utf8)
        let encodedProfile = Array(profileJSON.utf8)
        let raw = encodedDevice.withUnsafeBufferPointer { device in
            encodedProfile.withUnsafeBufferPointer { profile in
                bxg_client_create_json(device.baseAddress, device.count, profile.baseAddress, profile.count)
            }
        }
        let result = try Self.unwrapEnvelope(raw)
        guard let data = result.data(using: .utf8),
              let object = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let value = object["handle"] as? NSNumber,
              value.uint64Value > 0 else {
            throw BeixiaoguoCoreError(code: "invalid_handle", message: "Core returned an invalid client handle.")
        }
        self.init(handle: value.uint64Value)
    }

    private init(handle: UInt64) {
        self.handle = handle
    }

    deinit {
        let oldHandle = handle
        if oldHandle != 0, let raw = bxg_client_close(oldHandle, 0) {
            bxg_free_string(raw)
        }
    }

    private static func takeString(_ raw: UnsafeMutablePointer<CChar>?) throws -> String {
        guard let raw else {
            throw BeixiaoguoCoreError(code: "invalid_response", message: "Core returned a null response pointer.")
        }
        defer { bxg_free_string(raw) }
        return String(cString: raw)
    }

    private static func unwrapEnvelope(_ raw: UnsafeMutablePointer<CChar>?) throws -> String {
        let text = try takeString(raw)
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
        lock.lock()
        defer { lock.unlock() }
        guard handle != 0 else {
            throw BeixiaoguoCoreError(code: "closed", message: "Client is closed.")
        }
        let operationBytes = Array(operation.utf8)
        let argumentsData = try JSONSerialization.data(withJSONObject: arguments, options: [.sortedKeys])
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
        return try Self.unwrapEnvelope(raw)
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
    public func resetProfile() throws -> String { try call("ResetProfile") }
    public func replaceDeviceProfile() throws -> String { try call("ReplaceDeviceProfile") }
    public func profileJSON() throws -> String { try call("ProfileJSON") }

    public func setOperationTimeoutMillis(_ milliseconds: Int64) throws {
        _ = try call("SetOperationTimeoutMillis", ["milliseconds": milliseconds])
    }

    public func cancel() throws { _ = try call("Cancel") }

    public func close(graceMillis: UInt32 = 5_000) throws {
        lock.lock()
        defer { lock.unlock() }
        guard handle != 0 else { return }
        let oldHandle = handle
        handle = 0
        try Self.unwrapEnvelope(bxg_client_close(oldHandle, graceMillis))
    }
}
