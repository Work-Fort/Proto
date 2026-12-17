// Package wire encodes and decodes WorkFort Protobuf messages as
// deterministic snake_case ProtoJSON, and wraps them in Standard Webhooks
// envelopes.
//
// Every WorkFort service must use these helpers (or the TypeScript and Rust
// equivalents) so all languages agree on the JSON shape:
//
//   - field names are the proto names (snake_case), never lowerCamelCase;
//   - unknown fields are ignored on decode, so producers can add fields
//     without breaking older consumers;
//   - output is compact JSON with no insignificant whitespace.
package wire

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"
)

// Standard Webhooks HTTP header names.
const (
	HeaderWebhookID        = "webhook-id"
	HeaderWebhookTimestamp = "webhook-timestamp"
	HeaderWebhookSignature = "webhook-signature"
)

// MarshalOptions are the ProtoJSON options used by Marshal.
var MarshalOptions = protojson.MarshalOptions{UseProtoNames: true}

// UnmarshalOptions are the ProtoJSON options used by Unmarshal.
var UnmarshalOptions = protojson.UnmarshalOptions{DiscardUnknown: true}

// Marshal encodes m as compact snake_case ProtoJSON.
func Marshal(m proto.Message) ([]byte, error) {
	raw, err := MarshalOptions.Marshal(m)
	if err != nil {
		return nil, err
	}
	// protojson deliberately randomises insignificant whitespace; compact it
	// so the output is byte-stable.
	var buf bytes.Buffer
	if err := json.Compact(&buf, raw); err != nil {
		return nil, err
	}
	return buf.Bytes(), nil
}

// Unmarshal decodes ProtoJSON into m, ignoring unknown fields. Both the
// snake_case proto names and lowerCamelCase JSON names are accepted.
func Unmarshal(b []byte, m proto.Message) error {
	return UnmarshalOptions.Unmarshal(b, m)
}

// envelope is the Standard Webhooks body. Field order is the wire order.
type envelope struct {
	Type      string          `json:"type"`
	Timestamp json.RawMessage `json:"timestamp"`
	Data      json.RawMessage `json:"data"`
}

// MarshalStandardWebhook encodes payload as the `data` of a Standard
// Webhooks body: {"type": eventType, "timestamp": "<RFC 3339>", "data": {...}}.
// The timestamp is formatted like a ProtoJSON Timestamp (UTC, "Z" suffix,
// 0, 3, 6 or 9 fractional digits).
func MarshalStandardWebhook(eventType string, ts time.Time, payload proto.Message) ([]byte, error) {
	if eventType == "" {
		return nil, errors.New("wire: standard webhook type is empty")
	}
	if payload == nil {
		return nil, errors.New("wire: standard webhook payload is nil")
	}
	data, err := Marshal(payload)
	if err != nil {
		return nil, fmt.Errorf("wire: marshal webhook data: %w", err)
	}
	stamp, err := Marshal(timestamppb.New(ts))
	if err != nil {
		return nil, fmt.Errorf("wire: marshal webhook timestamp: %w", err)
	}
	return json.Marshal(envelope{Type: eventType, Timestamp: stamp, Data: data})
}

// UnmarshalStandardWebhook decodes a Standard Webhooks body, decoding its
// `data` into dst. It returns the event type and timestamp. Callers that
// route on the type before choosing dst can use PeekStandardWebhook first.
func UnmarshalStandardWebhook(raw []byte, dst proto.Message) (eventType string, ts time.Time, err error) {
	env, ts, err := decodeEnvelope(raw)
	if err != nil {
		return "", time.Time{}, err
	}
	if dst != nil {
		if len(env.Data) == 0 || bytes.Equal(env.Data, []byte("null")) {
			return "", time.Time{}, errors.New("wire: standard webhook has no data")
		}
		if err := Unmarshal(env.Data, dst); err != nil {
			return "", time.Time{}, fmt.Errorf("wire: unmarshal webhook data (type %q): %w", env.Type, err)
		}
	}
	return env.Type, ts, nil
}

// PeekStandardWebhook returns the event type and timestamp of a Standard
// Webhooks body without decoding its data.
func PeekStandardWebhook(raw []byte) (eventType string, ts time.Time, err error) {
	return UnmarshalStandardWebhook(raw, nil)
}

func decodeEnvelope(raw []byte) (envelope, time.Time, error) {
	var env envelope
	if err := json.Unmarshal(raw, &env); err != nil {
		return envelope{}, time.Time{}, fmt.Errorf("wire: decode standard webhook: %w", err)
	}
	if env.Type == "" {
		return envelope{}, time.Time{}, errors.New("wire: standard webhook has no type")
	}
	var stamp string
	if err := json.Unmarshal(env.Timestamp, &stamp); err != nil {
		return envelope{}, time.Time{}, fmt.Errorf("wire: standard webhook timestamp: %w", err)
	}
	ts, err := time.Parse(time.RFC3339Nano, stamp)
	if err != nil {
		return envelope{}, time.Time{}, fmt.Errorf("wire: standard webhook timestamp: %w", err)
	}
	return env, ts, nil
}
