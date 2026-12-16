#[path = "../src/error.rs"]
mod error;
#[path = "../src/frontend_contract.rs"]
mod frontend_contract;

use frontend_contract::{Availability, Request, SearchParams, SearchResponse, SuggestionKind};
use serde_json::{json, Value};

fn examples() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "../../contracts/v1/examples/frontend-search.json"
    ))
    .unwrap()
}

fn decode_request(value: &Value) -> Result<SearchParams, error::PublicError> {
    serde_json::from_value::<Request>(value.clone())
        .map_err(|_| error::PublicError::from_code("INVALID_REQUEST"))?
        .search()
}

fn error_json(error: error::PublicError) -> Value {
    serde_json::to_value(error).unwrap()
}

#[test]
fn shared_examples_preserve_pagination_and_edited_filters() {
    let examples = examples();
    for (index, example) in examples.iter().enumerate() {
        let request = &example["request"];
        let request_id = request["id"].as_str().unwrap();
        let params =
            decode_request(request).unwrap_or_else(|error| panic!("{}", error_json(error)));
        match params {
            SearchParams::Text(params) => assert!(params.query.contains("Marie")),
            SearchParams::Edited(params) => {
                assert_eq!(params.filters.person_ids, ["person_1"]);
                assert!(params.filters.place_id.is_none());
                assert!(params.visual_text.contains("vélo"));
            }
        }
        let page = SearchResponse::decode(example["response"].clone(), request_id)
            .unwrap_or_else(|error| panic!("{}", error_json(error)));
        assert!(page.visual_text.contains("vélo"));
        assert!(page.filters.objects.is_empty());
        assert!(page.items[0].score.is_finite());
        if index == 0 {
            assert_eq!(page.next_cursor.as_deref(), Some("page_2"));
            assert_eq!(examples[1]["request"]["params"]["cursor"], "page_2");
            assert!(matches!(page.suggestions[0].kind, SuggestionKind::Person));
            assert_eq!(page.suggestions[0].label, "Marie");
            assert_eq!(page.suggestions[0].candidates[1].label, "Marie B.");
        } else {
            assert!(page.next_cursor.is_none());
        }
        if index == 1 {
            assert!(matches!(
                page.items[0].availability,
                Availability::SourceOffline
            ));
        }
    }
}

#[test]
fn rejects_unknown_versions_mixed_search_modes_and_invalid_responses() {
    let examples = examples();
    let mut request = examples[0]["request"].clone();
    request["version"] = json!(2);
    let error = error_json(decode_request(&request).unwrap_err());
    assert_eq!(error["code"], "VERSION_MISMATCH");
    assert_eq!(error["retryable"], false);
    request["version"] = json!(1);
    request["params"]["visual_text"] = json!("vélo");
    assert_eq!(
        error_json(decode_request(&request).unwrap_err())["code"],
        "INVALID_REQUEST"
    );

    let mut response = examples[0]["response"].clone();
    response["version"] = json!(2);
    let error = error_json(SearchResponse::decode(response.clone(), "r1").unwrap_err());
    assert_eq!(error["code"], "VERSION_MISMATCH");
    response["version"] = json!(1);
    assert!(SearchResponse::decode(response.clone(), "r2").is_err());
    response["result"]
        .as_object_mut()
        .unwrap()
        .remove("next_cursor");
    assert!(SearchResponse::decode(response, "r1").is_err());
}
