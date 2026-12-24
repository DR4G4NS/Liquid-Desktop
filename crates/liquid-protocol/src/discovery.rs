//! Site discovery is a read-only operation. Saving a selection uses CreateBatch.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "discovery_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum DiscoveryRequest {
    Crawl {
        url: String,
        depth: u8,
        #[serde(default)]
        path_contains: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryReply {
    pub urls: Vec<String>,
    pub pages: u16,
    pub skipped: u16,
    pub truncated: bool,
    pub reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    #[test]
    fn discovery_operation_round_trips_through_actual_command_envelope() {
        let request = DiscoveryRequest::Crawl {
            url: "https://docs.invalid/".to_owned(),
            depth: 1,
            path_contains: ".pdf".into(),
        };
        let data = serde_json::to_vec(&Command::Discover(request.clone())).unwrap();
        assert!(
            matches!(serde_json::from_slice::<Command>(&data).unwrap(), Command::Discover(found) if found == request)
        );
    }
}
