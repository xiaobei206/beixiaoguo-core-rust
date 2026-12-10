package main

import (
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"time"

	core "github.com/xiaobei206/beixiaoguo-core"
)

const (
	expectedSourceSHA = "b4e4685d1f41246b2d418c68322853c4b88a3541"
	registerOrigin    = "https://register.example.invalid"
	activationOrigin  = "https://activation.example.invalid"
	fixedTimestampMS  = int64(1796292672345)
)

type requestSnapshot struct {
	Method      string            `json:"method"`
	URL         string            `json:"url"`
	Headers     map[string]string `json:"headers"`
	BodyBase64  string            `json:"body_base64"`
	BodySHA256  string            `json:"body_sha256"`
}

type oracleSnapshot struct {
	SourceSHA    string          `json:"source_sha"`
	Registration requestSnapshot `json:"registration"`
	Heartbeat    requestSnapshot `json:"heartbeat"`
}

func main() {
	if len(os.Args) != 2 {
		fail("usage: oracle <synthetic-profile.json>")
	}
	sourceSHA := os.Getenv("BXG_GO_CORE_SHA")
	if sourceSHA != expectedSourceSHA {
		fail("Go source SHA mismatch: got %q, expected %q", sourceSHA, expectedSourceSHA)
	}
	profileBytes, err := os.ReadFile(os.Args[1])
	if err != nil {
		fail("read profile fixture: %v", err)
	}
	var profile core.DeviceProfile
	if err := json.Unmarshal(profileBytes, &profile); err != nil {
		fail("decode profile fixture: %v", err)
	}
	if err := profile.Validate(); err != nil {
		fail("validate profile fixture: %v", err)
	}

	protocol := core.V103DeviceProtocol{
		RegisterOrigin:   registerOrigin,
		ActivationOrigin: activationOrigin,
	}
	now := time.UnixMilli(fixedTimestampMS).UTC()
	registrationRequest, err := protocol.BuildRegistrationRequest(profile, now)
	if err != nil {
		fail("build registration request: %v", err)
	}
	registeredProfile := profile
	registeredProfile.DeviceID = "7100000000000011"
	registeredProfile.InstallID = "7200000000000022"
	heartbeatRequest, err := protocol.BuildHeartbeatRequest(registeredProfile, now)
	if err != nil {
		fail("build heartbeat request: %v", err)
	}
	registration, err := snapshot(registrationRequest)
	if err != nil {
		fail("snapshot registration request: %v", err)
	}
	heartbeat, err := snapshot(heartbeatRequest)
	if err != nil {
		fail("snapshot heartbeat request: %v", err)
	}
	if err := json.NewEncoder(os.Stdout).Encode(oracleSnapshot{
		SourceSHA: sourceSHA, Registration: registration, Heartbeat: heartbeat,
	}); err != nil {
		fail("encode oracle output: %v", err)
	}
}

func snapshot(request *http.Request) (requestSnapshot, error) {
	body, err := io.ReadAll(request.Body)
	if err != nil {
		return requestSnapshot{}, err
	}
	if err := request.Body.Close(); err != nil {
		return requestSnapshot{}, err
	}
	sum := sha256.Sum256(body)
	return requestSnapshot{
		Method: request.Method,
		URL: request.URL.String(),
		Headers: map[string]string{
			"accept":                     request.Header.Get("Accept"),
			"user-agent":                 request.Header.Get("User-Agent"),
			"content-type":               request.Header.Get("Content-Type"),
			"log-encode-type":            request.Header.Get("log-encode-type"),
			"sdk-version":                request.Header.Get("sdk-version"),
			"passport-sdk-version":        request.Header.Get("passport-sdk-version"),
			"x-vc-bdturing-sdk-version":   request.Header.Get("x-vc-bdturing-sdk-version"),
			"x-ss-dp":                    request.Header.Get("x-ss-dp"),
			"x-ss-stub":                  request.Header.Get("X-SS-STUB"),
		},
		BodyBase64: base64.StdEncoding.EncodeToString(body),
		BodySHA256: hex.EncodeToString(sum[:]),
	}, nil
}

func fail(format string, args ...any) {
	fmt.Fprintf(os.Stderr, format+"\n", args...)
	os.Exit(1)
}
