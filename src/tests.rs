use crate::{
    FinishReason, FunctionCall, FunctionCallingMode, FunctionDeclaration, FunctionResponse, Gemini,
    GenerationResponse, Message, Model, Part, Role, ToolConfig,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[test]
fn test_model_deserialization() {
    #[derive(Serialize, Deserialize)]
    struct Response {
        model: Model,
    }

    let response = Response {
        model: Model::Custom("models/custom_gemini_model".to_string()),
    };
    let serialized = serde_json::to_string(&response).unwrap();
    let deserialized: Response = serde_json::from_str(&serialized).unwrap();
    assert_eq!(deserialized.model, response.model);

    let response = Response {
        model: Model::Gemini25Flash,
    };
    let serialized = serde_json::to_string(&response).unwrap();
    let deserialized: Response = serde_json::from_str(&serialized).unwrap();
    assert_eq!(deserialized.model, response.model);
}

#[test]
fn test_thought_signature_deserialization() {
    // Test JSON that includes thoughtSignature like in the provided API response
    let json_response = json!({
        "candidates": [
            {
                "content": {
                    "parts": [
                        {
                            "functionCall": {
                                "id": "call_weather_123",
                                "name": "get_current_weather",
                                "args": {
                                    "location": "Kaohsiung Zuoying District"
                                }
                            },
                            "thoughtSignature": "CtwFAVSoXO4WSz0Ri3HddDzPQzsB8EaYsiQobiBKOzGOaAPM0d4DewrzUmhCnZbdboz+n+6v503fcy4epZC2bomn247laY6RHtKTc0UA8scj1DW/Y8w9AsfvjDX1adpIi043qjivTtowjxKAIesKoO69mFj6HTmGRI6sE1hamsIblZGZypowxnBQmxqJftl1aebB7kQN+MoYSeX+OU1z/8G+RXE+cb9cvwdAGIZjHXoGgEaIigYlrjTkZjRGBiI+gC2AcLNe32MHVla2/dmV8O7k8Cl45ksH+4srYABtmXLxjxwQK6s2bjVngvaRcBTCK4AUHiDb1j54n3Fls5J1i9k2sd6OcJYJuRlfwuxv2RMZ+V8zLdNthfSWtZwuJslkOD3uZCkEhO/hI6nAKcyuSokdAKtOw9g6LWORnEQoUJ+BaTVymN1tuJzbzrS9kPP5d3QJfFdQaILkk8CUdnGOEcngvlINN4MGNTQYN+0Au/JFWDWj33T5LZWkbDMp+yIpqFkZuRYwjW/9KOR6qFbxzvJyQcAKTxf0Sq7UfHTYBXTVp0/N4cDWRv+5DF0UOp+6emnPslCmaRK8JEGkmKkYXCzR6PpopfdzHHSDQHbNjjwr0h9ADZKehiB/cB1Jjy0oyBOM3HSHyuzcP8CO4NoAXOUM/VP5P41ys9TdeaPZAZ1E3cGQI4pifFVPdy3o33QSYqS1ce5Wxbeud06+d+sz2O7jJrfHMdgYpcO/2RcXQyK/GVIlDkWyxpYtBZhlkh3vLxPVmV/JJv5DQSS3YNTFSbfbwC8DtrI6YNFK5Vo07cl6mAY+U8b4ziFJk2HGuO27jq5EnhJE6v39HCfXTa8cKaLzpIURJSOs12S1rc3pqXdv4VBL6dp+Yjr8eQPxYRP93QzZMFXcYZ+Vc2H5mbnXbvTxVdYT7Qpu7aK1o6csSOMOx47NzZnOnlTWNJUxtU5UIZJ2JelOt/NsWnVJZY8D"
                        }
                    ],
                    "role": "model"
                },
                "finishReason": "STOP",
                "index": 0
            }
        ],
        "usageMetadata": {
            "promptTokenCount": 70,
            "candidatesTokenCount": 21,
            "totalTokenCount": 255,
            "thoughtsTokenCount": 164
        },
        "modelVersion": "gemini-2.5-pro",
        "responseId": "CCm8aJjzBaWh1MkP_cLEgQo"
    });

    // Test deserialization
    let response: GenerationResponse = serde_json::from_value(json_response).unwrap();

    // Verify basic structure
    assert_eq!(response.candidates.len(), 1);
    let candidate = &response.candidates[0];
    assert_eq!(candidate.finish_reason, Some(FinishReason::Stop));

    // Check content parts
    let parts = candidate.content.parts.as_ref().unwrap();
    assert_eq!(parts.len(), 1);

    // Verify the part is a function call with thought signature
    match &parts[0] {
        Part::FunctionCall {
            function_call,
            thought_signature,
        } => {
            assert_eq!(function_call.id.as_deref(), Some("call_weather_123"));
            assert_eq!(function_call.name, "get_current_weather");
            assert_eq!(function_call.args["location"], "Kaohsiung Zuoying District");

            // Verify thought signature is present and not empty
            assert!(thought_signature.is_some());
            let signature = thought_signature.as_ref().unwrap();
            assert!(!signature.is_empty());
            assert!(signature.starts_with("CtwFAVSoXO4WSz0Ri3HddDzPQzsB8EaYsiQobiBKOzGOaAPM"));
        }
        _ => panic!("Expected FunctionCall part"),
    }

    // Test the function_calls_with_thoughts method
    let function_calls_with_thoughts = response.function_calls_with_thoughts();
    assert_eq!(function_calls_with_thoughts.len(), 1);

    let (function_call, thought_signature) = &function_calls_with_thoughts[0];
    assert_eq!(function_call.id.as_deref(), Some("call_weather_123"));
    assert_eq!(function_call.name, "get_current_weather");
    assert!(thought_signature.is_some());

    // Test usage metadata with thinking tokens
    assert!(response.usage_metadata.is_some());
    let usage = response.usage_metadata.as_ref().unwrap();
    assert_eq!(usage.thoughts_token_count, Some(164));
}

#[test]
fn test_function_call_with_thought_signature() {
    // Test creating a FunctionCall with thought signature
    let function_call = FunctionCall::with_thought_signature(
        "test_function",
        json!({"param": "value"}),
        "test_thought_signature",
    );

    assert_eq!(function_call.name, "test_function");
    assert_eq!(function_call.args["param"], "value");
    assert_eq!(
        function_call.thought_signature,
        Some("test_thought_signature".to_string())
    );

    // Test serialization
    let serialized = serde_json::to_string(&function_call).unwrap();
    println!("Serialized FunctionCall: {serialized}");
    let json: serde_json::Value = serde_json::from_str(&serialized).unwrap();
    assert_eq!(json["thought_signature"], "test_thought_signature");
    assert!(json.get("thoughtSignature").is_none());

    // Test deserialization
    let deserialized: FunctionCall = serde_json::from_str(&serialized).unwrap();
    assert_eq!(deserialized, function_call);
}

#[test]
fn test_function_call_without_thought_signature() {
    // Test creating a FunctionCall without thought signature (backward compatibility)
    let function_call = FunctionCall::new("test_function", json!({"param": "value"}));

    assert_eq!(function_call.name, "test_function");
    assert_eq!(function_call.args["param"], "value");
    assert_eq!(function_call.thought_signature, None);

    // Test serialization should not include thought_signature field when None
    let serialized = serde_json::to_string(&function_call).unwrap();
    println!("Serialized FunctionCall without thought: {serialized}");
    assert!(!serialized.contains("thought_signature"));
}

#[test]
fn test_function_call_with_id_serialization() {
    let function_call =
        FunctionCall::new("test_function", json!({"param": "value"})).with_id("call_123");

    let serialized = serde_json::to_value(&function_call).unwrap();
    assert_eq!(serialized["id"], "call_123");
    assert_eq!(serialized["name"], "test_function");
}

#[test]
fn test_function_response_with_id_serialization() {
    let function_response =
        FunctionResponse::new("test_function", json!({"result": "ok"})).with_id("call_123");

    let serialized = serde_json::to_value(&function_response).unwrap();
    assert_eq!(serialized["id"], "call_123");
    assert_eq!(serialized["name"], "test_function");
    assert_eq!(serialized["response"]["result"], "ok");
}

#[test]
fn test_function_call_and_response_round_trip_without_id() {
    let call_json = json!({"name": "get_weather", "args": {}});
    let response_json = json!({"name": "get_weather", "response": {"temperature": 22}});
    let call: FunctionCall = serde_json::from_value(call_json.clone()).unwrap();
    let response: FunctionResponse = serde_json::from_value(response_json.clone()).unwrap();

    assert_eq!(call.id, None);
    assert_eq!(response.id, None);
    assert_eq!(serde_json::to_value(call).unwrap(), call_json);
    assert_eq!(serde_json::to_value(response).unwrap(), response_json);
}

#[test]
fn test_legacy_tool_config_deserializes_and_serializes_as_camel_case() {
    let config: ToolConfig = serde_json::from_value(json!({
        "function_calling_config": {"mode": "ANY"},
        "retrieval_config": {"latLng": {"latitude": 25.0, "longitude": 121.5}},
        "include_server_side_tool_invocations": false
    }))
    .unwrap();

    assert_eq!(
        serde_json::to_value(config).unwrap(),
        json!({
            "functionCallingConfig": {"mode": "ANY"},
            "retrievalConfig": {"latLng": {"latitude": 25.0, "longitude": 121.5}},
            "includeServerSideToolInvocations": false
        })
    );
}

#[test]
fn test_parallel_function_responses_preserve_call_ids_and_thought_signature() {
    let model_turn = json!({
        "role": "model",
        "parts": [
            {
                "functionCall": {
                    "id": "call_tokyo",
                    "name": "get_weather",
                    "args": {"city": "Tokyo"}
                },
                "thoughtSignature": "c2lnbmF0dXJl"
            },
            {
                "functionCall": {
                    "id": "call_osaka",
                    "name": "get_weather",
                    "args": {"city": "Osaka"}
                }
            }
        ]
    });
    let response: GenerationResponse = serde_json::from_value(json!({
        "candidates": [{"content": model_turn.clone()}]
    }))
    .unwrap();
    let results = response.function_calls().into_iter().map(|call| {
        FunctionResponse::new(&call.name, json!({"city": call.args["city"]}))
            .with_id(call.id.as_deref().unwrap())
    });
    let request = Gemini::new("test-key")
        .unwrap()
        .generate_content()
        .with_function(FunctionDeclaration::new("get_weather", "Get weather", None))
        .with_function_calling_config(
            FunctionCallingMode::Validated,
            Some(vec!["get_weather".into()]),
        )
        .with_include_server_side_tool_invocations(true)
        .with_user_message("Check the weather in Tokyo and Osaka.")
        .with_message(Message {
            content: response.candidates[0].content.clone(),
            role: Role::Model,
        })
        .with_function_responses(results)
        .build();

    let serialized = serde_json::to_value(request).unwrap();
    assert_eq!(
        serialized["toolConfig"],
        json!({
            "functionCallingConfig": {
                "mode": "VALIDATED",
                "allowedFunctionNames": ["get_weather"]
            },
            "includeServerSideToolInvocations": true
        })
    );
    assert_eq!(
        serialized["contents"],
        json!([
            {"role": "user", "parts": [{"text": "Check the weather in Tokyo and Osaka."}]},
            model_turn,
            {
                "role": "user",
                "parts": [
                    {"functionResponse": {
                        "id": "call_tokyo", "name": "get_weather", "response": {"city": "Tokyo"}
                    }},
                    {"functionResponse": {
                        "id": "call_osaka", "name": "get_weather", "response": {"city": "Osaka"}
                    }}
                ]
            }
        ])
    );
}

#[test]
fn test_multi_turn_content_structure() {
    // Test that we can create proper multi-turn content structure for maintaining thought context
    use crate::{Content, Part, Role};

    // Simulate a function call with thought signature from first turn
    let function_call = FunctionCall::with_thought_signature(
        "get_weather",
        json!({"location": "Tokyo"}),
        "sample_thought_signature",
    );

    // Create model content with function call and thought signature
    let model_content = Content {
        parts: Some(vec![Part::FunctionCall {
            function_call: function_call.clone(),
            thought_signature: Some("sample_thought_signature".to_string()),
        }]),
        role: Some(Role::Model),
    };

    // Verify structure
    assert!(model_content.parts.is_some());
    assert_eq!(model_content.role, Some(Role::Model));

    // Test serialization of the complete structure first
    let serialized = serde_json::to_string(&model_content).unwrap();
    println!("Serialized multi-turn content: {serialized}");

    // Verify it contains the thought signature
    assert!(serialized.contains("thoughtSignature"));
    assert!(serialized.contains("sample_thought_signature"));

    let parts = model_content.parts.unwrap();
    assert_eq!(parts.len(), 1);

    match &parts[0] {
        Part::FunctionCall {
            function_call,
            thought_signature,
        } => {
            assert_eq!(function_call.name, "get_weather");
            assert_eq!(
                thought_signature.as_ref().unwrap(),
                "sample_thought_signature"
            );
        }
        _ => panic!("Expected FunctionCall part"),
    }

    let content_from_helper = Content::function_call(function_call);
    let helper_json = serde_json::to_value(&content_from_helper).unwrap();
    assert_eq!(
        helper_json["parts"][0]["thoughtSignature"],
        "sample_thought_signature"
    );
    assert!(helper_json["parts"][0]["functionCall"]
        .get("thoughtSignature")
        .is_none());
    assert!(helper_json["parts"][0]["functionCall"]
        .get("thought_signature")
        .is_none());
}

#[test]
fn test_text_with_thought_signature() {
    use crate::GenerationResponse;

    // Test JSON similar to the provided API response
    let json_response = json!({
        "candidates": [
            {
                "content": {
                    "parts": [
                        {
                            "text": "**Okay, here's what I'm thinking:**\n\nThe user wants me to show them...",
                            "thought": true
                        },
                        {
                            "text": "The following functions are available in the environment: `chat.get_message_count()`",
                            "thoughtSignature": "Cs4BA.../Yw="
                        }
                    ],
                    "role": "model"
                },
                "finishReason": "STOP",
                "index": 0
            }
        ],
        "usageMetadata": {
            "promptTokenCount": 36,
            "candidatesTokenCount": 18,
            "totalTokenCount": 96,
            "thoughtsTokenCount": 42
        },
        "modelVersion": "gemini-2.5-flash",
        "responseId": "gIC..."
    });

    // Test deserialization
    let response: GenerationResponse = serde_json::from_value(json_response).unwrap();

    // Verify basic structure
    assert_eq!(response.candidates.len(), 1);
    let candidate = &response.candidates[0];

    // Check content parts
    let parts = candidate.content.parts.as_ref().unwrap();
    assert_eq!(parts.len(), 2);

    // Check first part (thought without signature)
    match &parts[0] {
        Part::Text {
            text,
            thought,
            thought_signature,
        } => {
            assert_eq!(*thought, Some(true));
            assert_eq!(*thought_signature, None);
            assert!(text.contains("here's what I'm thinking"));
        }
        _ => panic!("Expected Text part for first element"),
    }

    // Check second part (text with thought signature)
    match &parts[1] {
        Part::Text {
            text,
            thought,
            thought_signature,
        } => {
            assert_eq!(*thought, None);
            assert!(thought_signature.is_some());
            assert_eq!(thought_signature.as_ref().unwrap(), "Cs4BA.../Yw=");
            assert!(text.contains("chat.get_message_count"));
        }
        _ => panic!("Expected Text part for second element"),
    }

    // Test the new text_with_thoughts method
    let text_with_thoughts = response.text_with_thoughts();
    assert_eq!(text_with_thoughts.len(), 2);

    let (first_text, is_thought, thought_sig) = &text_with_thoughts[0];
    assert!(*is_thought);
    assert!(thought_sig.is_none());
    assert!(first_text.contains("here's what I'm thinking"));

    let (second_text, is_thought, thought_sig) = &text_with_thoughts[1];
    assert!(!(*is_thought));
    assert!(thought_sig.is_some());
    assert_eq!(thought_sig.unwrap(), "Cs4BA.../Yw=");
    assert!(second_text.contains("chat.get_message_count"));
}

#[test]
fn test_content_creation_with_thought_signature() {
    // Test creating content with thought signature
    use crate::Content;
    let content = Content::text_with_thought_signature("Test response", "test_signature_123");

    let parts = content.parts.as_ref().unwrap();
    assert_eq!(parts.len(), 1);

    match &parts[0] {
        Part::Text {
            text,
            thought,
            thought_signature,
        } => {
            assert_eq!(text, "Test response");
            assert_eq!(*thought, None);
            assert_eq!(thought_signature.as_ref().unwrap(), "test_signature_123");
        }
        _ => panic!("Expected Text part"),
    }

    // Test creating thought content with signature
    let thought_content =
        Content::thought_with_signature("This is my thinking process", "thought_signature_456");

    let parts = thought_content.parts.as_ref().unwrap();
    assert_eq!(parts.len(), 1);

    match &parts[0] {
        Part::Text {
            text,
            thought,
            thought_signature,
        } => {
            assert_eq!(text, "This is my thinking process");
            assert_eq!(*thought, Some(true));
            assert_eq!(thought_signature.as_ref().unwrap(), "thought_signature_456");
        }
        _ => panic!("Expected Text part"),
    }

    // Test serialization
    let serialized = serde_json::to_string(&content).unwrap();
    println!("Serialized content with thought signature: {serialized}");
    assert!(serialized.contains("thoughtSignature"));
    assert!(serialized.contains("test_signature_123"));

    // Test serialization of thought content
    let serialized_thought = serde_json::to_string(&thought_content).unwrap();
    println!("Serialized thought content: {serialized_thought}");
    assert!(serialized_thought.contains("thoughtSignature"));
    assert!(serialized_thought.contains("thought_signature_456"));
    assert!(serialized_thought.contains("\"thought\":true"));
}

#[test]
fn test_builder_safety_settings() {
    use crate::{GeminiBuilder, HarmBlockThreshold, HarmCategory, SafetySetting};

    let client = GeminiBuilder::new("_key").build().unwrap();

    let settings = vec![SafetySetting {
        category: HarmCategory::Harassment,
        threshold: HarmBlockThreshold::BlockNone,
    }];

    let builder = client
        .generate_content()
        .with_safety_settings(settings.clone());

    let request = builder.build();

    assert!(request.safety_settings.is_some());
    let req_settings = request.safety_settings.unwrap();
    assert_eq!(req_settings.len(), 1);
    assert_eq!(req_settings[0].category, HarmCategory::Harassment);
}

#[test]
fn test_finish_reason_no_image_deserialization() {
    let response: GenerationResponse = serde_json::from_value(json!({
        "candidates": [{"content": {"role": "model"}, "finishReason": "NO_IMAGE", "index": 0}]
    }))
    .unwrap();

    assert_eq!(
        response.candidates[0].finish_reason,
        Some(FinishReason::NoImage)
    );
}

#[test]
fn test_finish_reason_unknown_value_round_trip() {
    let reason: FinishReason = serde_json::from_value(json!("SOMETHING_NEW")).unwrap();

    assert_eq!(reason, FinishReason::Unknown("SOMETHING_NEW".to_string()));
    assert_eq!(
        serde_json::to_value(&reason).unwrap(),
        json!("SOMETHING_NEW")
    );
}

#[test]
fn test_finish_reason_known_values_round_trip() {
    for (reason, name) in [
        (FinishReason::Stop, "STOP"),
        (FinishReason::Other, "OTHER"),
        (
            FinishReason::ImageProhibitedContent,
            "IMAGE_PROHIBITED_CONTENT",
        ),
        (FinishReason::ImageOther, "IMAGE_OTHER"),
        (FinishReason::NoImage, "NO_IMAGE"),
        (FinishReason::ImageRecitation, "IMAGE_RECITATION"),
        (FinishReason::MalformedResponse, "MALFORMED_RESPONSE"),
        (FinishReason::Continuation, "CONTINUATION"),
    ] {
        assert_eq!(serde_json::to_value(&reason).unwrap(), json!(name));
        assert_eq!(
            serde_json::from_value::<FinishReason>(json!(name)).unwrap(),
            reason
        );
    }
}
