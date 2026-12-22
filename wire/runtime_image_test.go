package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
)

// runtimeImageSamples are the bodies of Hive's runtime image lookup.
func runtimeImageSamples() map[string]proto.Message {
	acp := &hivev1.RuntimeImage{Runtime: "adjutant-acp", ToolSet: "dev", Image: "localhost/adjutant-acp-dev:v1.2.0"}
	native := &hivev1.RuntimeImage{Runtime: "adjutant-native", ToolSet: "dev", Image: "localhost/adjutant-native-dev:v1.2.0"}
	return map[string]proto.Message{
		"hive/v1/runtime_image.json":                &hivev1.RuntimeImage{Runtime: native.Runtime, ToolSet: native.ToolSet, Image: native.Image},
		"hive/v1/list_runtime_images_response.json": &hivev1.ListRuntimeImagesResponse{Images: []*hivev1.RuntimeImage{acp, native}},
		"hive/v1/resolve_runtime_image_request_tool_set.json": &hivev1.ResolveRuntimeImageRequest{
			Runtime: "adjutant-native", ToolSet: "dev",
		},
		"hive/v1/resolve_runtime_image_request_current_image.json": &hivev1.ResolveRuntimeImageRequest{
			Runtime: "adjutant-native", CurrentImage: "localhost/adjutant-acp-dev:v1.1.0",
		},
		"hive/v1/runtime_image_not_found.json": &hivev1.RuntimeImageNotFound{
			Title: "Not Found", Status: 404, Detail: `no image for runtime "adjutant-native" and tool set "docs"`,
			Runtime: "adjutant-native", ToolSet: "docs",
		},
	}
}

func TestHiveRuntimeImageNotFoundReadsErrorBody(t *testing.T) {
	// Hive's usual error body, with the $schema link its REST layer adds.
	var got hivev1.RuntimeImageNotFound
	decodeReencode(t,
		`{"$schema":"https://hive.example/schemas/ErrorModel.json","title":"Not Found","status":404,"detail":"no image"}`,
		&got, `{"title":"Not Found","status":404,"detail":"no image"}`)

	var none hivev1.ListRuntimeImagesResponse
	decodeReencode(t, `{"images":[]}`, &none, `{}`)
}
