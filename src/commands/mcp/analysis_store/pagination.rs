use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};
use std::fmt;

const DEFAULT_PAGE_LIMIT: usize = 100;
const MAX_PAGE_LIMIT: usize = 1_000;

#[derive(Debug)]
pub struct PaginatedReport {
    pub text: String,
    pub metadata: Option<Value>,
}

pub(super) fn paginate_findings(
    report: &str,
    arguments: &Value,
) -> Result<PaginatedReport, String> {
    let offset = parse_usize(arguments, "offset")?;
    let limit = parse_usize(arguments, "limit")?;
    if offset.is_none() && limit.is_none() {
        return Ok(PaginatedReport {
            text: report.to_string(),
            metadata: None,
        });
    }

    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    if limit == 0 || limit > MAX_PAGE_LIMIT {
        return Err(format!("`limit` must be between 1 and {MAX_PAGE_LIMIT}"));
    }

    let (value, total) = parse_page(report, offset, limit)?;
    let start = offset.min(total);
    let end = start.saturating_add(limit).min(total);
    let text = serde_json::to_string_pretty(&value)
        .map_err(|error| format!("paginate failed: {error}"))?;
    Ok(PaginatedReport {
        text,
        metadata: Some(json!({
            "offset": offset,
            "limit": limit,
            "total": total,
            "returned": end - start,
            "next_offset": (end < total).then_some(end)
        })),
    })
}

fn parse_page(report: &str, offset: usize, limit: usize) -> Result<(Value, usize), String> {
    let start = offset;
    let end = offset.saturating_add(limit);
    let mut deserializer = serde_json::Deserializer::from_str(report);
    let page = PageReportSeed { start, end }
        .deserialize(&mut deserializer)
        .map_err(|error| {
            let message = error.to_string();
            if message.contains("analysis report object") || message.contains("findings array") {
                "analysis report has no findings array".to_string()
            } else {
                format!("paginate failed: {message}")
            }
        })?;
    deserializer
        .end()
        .map_err(|error| format!("paginate failed: {error}"))?;
    let total = page
        .total_findings
        .ok_or_else(|| "analysis report has no findings array".to_string())?;
    Ok((Value::Object(page.fields), total))
}

fn parse_usize(arguments: &Value, key: &str) -> Result<Option<usize>, String> {
    let Some(value) = arguments.get(key) else {
        return Ok(None);
    };
    let raw = value
        .as_u64()
        .ok_or_else(|| format!("`{key}` must be a non-negative integer"))?;
    usize::try_from(raw)
        .map(Some)
        .map_err(|_| format!("`{key}` is too large"))
}

struct PageReportSeed {
    start: usize,
    end: usize,
}

struct PageReport {
    fields: Map<String, Value>,
    total_findings: Option<usize>,
}

impl<'de> DeserializeSeed<'de> for PageReportSeed {
    type Value = PageReport;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(PageReportVisitor {
            start: self.start,
            end: self.end,
        })
    }
}

struct PageReportVisitor {
    start: usize,
    end: usize,
}

impl<'de> Visitor<'de> for PageReportVisitor {
    type Value = PageReport;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an analysis report object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut fields = Map::new();
        let mut total_findings = None;
        while let Some(key) = map.next_key::<String>()? {
            if key == "findings" {
                let page = map.next_value_seed(FindingsSeed {
                    start: self.start,
                    end: self.end,
                })?;
                total_findings = Some(page.total);
                fields.insert(key, Value::Array(page.items));
            } else {
                fields.insert(key, map.next_value()?);
            }
        }
        Ok(PageReport {
            fields,
            total_findings,
        })
    }
}

struct FindingsSeed {
    start: usize,
    end: usize,
}

struct FindingsPage {
    total: usize,
    items: Vec<Value>,
}

impl<'de> DeserializeSeed<'de> for FindingsSeed {
    type Value = FindingsPage;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(FindingsVisitor {
            start: self.start,
            end: self.end,
        })
    }
}

struct FindingsVisitor {
    start: usize,
    end: usize,
}

impl<'de> Visitor<'de> for FindingsVisitor {
    type Value = FindingsPage;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a findings array")
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut total = 0usize;
        let mut items = Vec::with_capacity(self.end.saturating_sub(self.start));
        while let Some(item) = sequence.next_element_seed(SelectedFindingSeed {
            selected: total >= self.start && total < self.end,
        })? {
            if total >= self.start && total < self.end {
                items.push(item);
            }
            total = total.saturating_add(1);
        }
        Ok(FindingsPage { total, items })
    }
}

struct SelectedFindingSeed {
    selected: bool,
}

impl<'de> DeserializeSeed<'de> for SelectedFindingSeed {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        if self.selected {
            Value::deserialize(deserializer)
        } else {
            IgnoredAny::deserialize(deserializer).map(|_| Value::Null)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_preserves_total_and_returns_next_offset() {
        let report = json!({
            "findings": [
                {"id": "one", "nested": {"evidence": [1, 2, 3]}},
                {"id": "two"},
                {"id": "three"}
            ],
            "other": {"kept": true}
        })
        .to_string();
        let page = paginate_findings(&report, &json!({"offset": 1, "limit": 1})).expect("paginate");
        let value: Value = serde_json::from_str(&page.text).expect("report JSON");
        assert_eq!(value["findings"], json!([{"id": "two"}]));
        assert_eq!(value["other"]["kept"], true);
        assert_eq!(page.metadata.as_ref().expect("metadata")["total"], 3);
        assert_eq!(page.metadata.as_ref().expect("metadata")["next_offset"], 2);
    }

    #[test]
    fn pagination_outside_findings_returns_an_empty_page() {
        let report = json!({ "findings": [1, 2], "other": true }).to_string();
        let page =
            paginate_findings(&report, &json!({"offset": 10, "limit": 2})).expect("paginate");
        let value: Value = serde_json::from_str(&page.text).expect("report JSON");
        assert_eq!(value["findings"], json!([]));
        assert_eq!(page.metadata.as_ref().expect("metadata")["offset"], 10);
        assert_eq!(
            page.metadata.as_ref().expect("metadata")["next_offset"],
            Value::Null
        );
    }

    #[test]
    fn pagination_requires_a_findings_array_and_respects_page_limit() {
        assert_eq!(
            paginate_findings("{\"other\":true}", &json!({"offset": 0})).unwrap_err(),
            "analysis report has no findings array"
        );
        assert!(
            paginate_findings("{\"findings\":[]}", &json!({"limit": 1_001}))
                .unwrap_err()
                .contains("between 1 and 1000")
        );
        assert_eq!(
            paginate_findings("{\"findings\":true}", &json!({"offset": 0})).unwrap_err(),
            "analysis report has no findings array"
        );
    }
}
