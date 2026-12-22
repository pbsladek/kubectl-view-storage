#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::policy::Exit;

#[test]
fn sample_age_uses_collection_time_and_preserves_future_observations() {
    let finished = Value::from("2026-12-22T18:06:00Z");
    for (timestamp, expected) in [
        ("2026-12-22T18:04:00Z", "2m ago"),
        ("2026-12-22T18:06:05Z", "5s after collection"),
    ] {
        assert_eq!(
            sample_time(&Value::from(timestamp), &finished),
            format!("{expected} ({timestamp})")
        );
    }
}

#[test]
fn backing_size_explanation_precedes_wide_details_and_coverage() {
    let mut report = Report {
        document: serde_json::from_str(include_str!("../../examples/contract/healthy/report.json"))
            .unwrap(),
        exit: Exit::Success,
        strict_conflict: None,
    };
    report.document["records"][0]["provisioned_bytes"] = "1".into();
    let output = text(&report, View::Table, true, false);
    let note = output
        .find("1 volume. The driver may be reporting")
        .unwrap();
    assert!(output.find("FS SIZE").unwrap() < note);
    assert!(note < output.find("Declared consumers").unwrap());
    assert!(note < output.find("Metrics:").unwrap());
}

#[test]
fn explicit_units_apply_to_inventory_metrics_and_issue_evidence_without_changing_data() {
    let report = Report {
        document: serde_json::from_str(include_str!(
            "../../examples/contract/field-pressure/report.json"
        ))
        .unwrap(),
        exit: Exit::Success,
        strict_conflict: None,
    };
    let original = report.document.clone();
    for view in [View::Tree, View::Table, View::Summary, View::Issues] {
        let mut options = TextOptions::new(view, false, false);
        options.units = Unit::Gb;
        let text = text_with_options(&report, options);
        assert!(text.contains("GB"), "{view:?}: {text}");
        assert!(!text.contains("GiB"), "{view:?}: {text}");
    }
    let mut options = TextOptions::new(View::Table, false, false);
    options.units = Unit::B;
    let text = text_with_options(&report, options);
    assert!(text.contains("107374182400.00 B"));
    assert!(text.contains("--")); // Unknown fields retain their presentation state.
    assert_eq!(report.document, original);
}

#[test]
fn compact_json_is_one_complete_line_with_a_trailing_newline() {
    let document =
        serde_json::json!({"label":"two\nlines", "bytes":"18446744073709551615", "unknown":null});
    let mut output = vec![];
    write_json(&mut output, &document).unwrap();
    assert_eq!(output.iter().filter(|byte| **byte == b'\n').count(), 1);
    assert_eq!(output.last(), Some(&b'\n'));
    assert!(!String::from_utf8_lossy(&output).contains(": "));
    assert_eq!(serde_json::from_slice::<Value>(&output).unwrap(), document);
}

#[test]
fn cost_counts_attempts_and_only_reports_confirmed_budget_exhaustion() {
    let mut report = serde_json::json!({"collection":{"cost":{
        "base_attempts":3,"enrichment_attempts":256,"enrichment_budget":256,
        "node_requests":2,"prometheus_requests":4,"response_bytes":12345
    }},"diagnostics":[]});
    let mut text = String::new();
    details::collection_cost(&mut text, &report, &mut Unbounded).unwrap();
    assert!(text.contains("265 requests") && text.contains("12345 bytes"));
    assert!(!text.contains("exhausted"));
    report["diagnostics"] = serde_json::json!([{"reason":"budget_exhausted"}]);
    details::collection_cost(&mut text, &report, &mut Unbounded).unwrap();
    assert_eq!(text.matches("Enrichment budget exhausted").count(), 1);
    assert!(
        details::collection_cost(
            &mut String::new(),
            &report,
            &mut Budget {
                remaining: 0,
                steps: 0
            }
        )
        .is_err()
    );
}

#[test]
fn collection_timing_uses_elapsed_duration_and_marks_watch_overruns() {
    let mut options = TextOptions::new(View::Table, false, false);
    options.collection_elapsed = Some(Duration::from_millis(250));
    let mut text = String::new();
    details::collection_timing(&mut text, options);
    assert!(text.is_empty());
    options.watch_interval = Some(Duration::from_millis(100));
    details::collection_timing(&mut text, options);
    assert_eq!(
        text,
        "Collection duration: 0.250s (longer than the 0.100s refresh interval)\n"
    );
    text.clear();
    options.watch_interval = Some(Duration::from_millis(250));
    details::collection_timing(&mut text, options);
    assert_eq!(text, "Collection duration: 0.250s\n");
    text.clear();
    options.watch_interval = None;
    options.wide = true;
    details::collection_timing(&mut text, options);
    assert_eq!(text, "Collection duration: 0.250s\n");
}

#[test]
fn metric_guidance_is_deduplicated_provider_specific_and_only_emitted_when_requested() {
    let mut report = serde_json::json!({"query":{"utilization":true,"metrics_source":"kubelet"},
        "summary":{"filesystem":{"coverage":{"by_reason":{}}},"inodes":{"coverage":{"by_reason":{}}}}});
    for (reason, expected) in [
        ("forbidden", "nodes/proxy"),
        ("consumers_unknown", "pod-list access"),
        ("no_live_consumer", "scheduled active or terminating pod"),
        ("max_age_exceeded", "--max-metrics-age"),
        ("timeout", "--request-timeout"),
        ("deadline_exceeded", "--timeout"),
        ("budget_exhausted", "Narrow the namespace"),
        ("no_sample", "CSI driver"),
    ] {
        let reasons = serde_json::json!({reason:1});
        for family in ["filesystem", "inodes"] {
            report["summary"][family]["coverage"]["by_reason"] = reasons.clone();
        }
        let text = metric_guidance(&report, &CancellationToken::new()).unwrap();
        assert!(text.contains(expected), "{reason}: {text}");
        assert_eq!(text.lines().count(), 1);
    }
    report["query"]["metrics_source"] = "prometheus".into();
    let mut text = String::new();
    details::metric_hints(&mut text, &report, &mut Unbounded).unwrap();
    assert!(text.contains("kubelet_volume_stats_*"));
    report["summary"]["filesystem"]["coverage"]["by_reason"] = serde_json::json!({"forbidden":1});
    text.clear();
    details::metric_hints(&mut text, &report, &mut Unbounded).unwrap();
    assert!(text.contains("separate credentials"));
    assert!(!text.contains("nodes/proxy"));
    report["query"]["utilization"] = false.into();
    text.clear();
    details::metric_hints(&mut text, &report, &mut Unbounded).unwrap();
    assert!(text.is_empty());
    report["query"]["utilization"] = true.into();
    assert!(
        details::metric_hints(
            &mut text,
            &report,
            &mut Budget {
                remaining: 0,
                steps: 0
            }
        )
        .is_err()
    );
}

#[test]
fn statistics_text_and_csv_expose_partial_values_growth_reasons_and_capacity_gaps() {
    use clap::Parser;
    let mut document: Value =
        serde_json::from_str(include_str!("../../examples/contract/healthy/report.json")).unwrap();
    document["records"][0]["requested_bytes"] = "120".into();
    document["records"][0]["bound_bytes"] = "100".into();
    document["records"][0]["provisioned_bytes"] = "150".into();
    document["summary"]["selection_complete"] = false.into();
    let mut query = crate::cli::Cli::try_parse_from(["cmd", "--view", "stats", "--units", "B"])
        .unwrap()
        .query("demo")
        .unwrap();
    crate::calculations::attach_checked(&mut document, &query, &mut Unbounded).unwrap();
    let mut report = Report {
        document,
        exit: Exit::Success,
        strict_conflict: None,
    };
    let text = text(&report, View::Stats, false, false);
    assert!(text.contains("120.00 B*") && text.contains("requested above bound 20.00 B"));
    let rows = csv_rows(&report.document);
    assert!(
        rows.iter()
            .all(|row| row.len() == CALCULATION_CSV_HEADER.len())
    );
    assert_eq!(rows[0][6], "false");
    assert_eq!(rows[0][7], "120");
    assert_eq!(rows[0][8], "120.00 B");
    let baseline = report.document.clone();
    query.baseline = Some(std::sync::Arc::new(
        crate::calculations::Baseline::from_document(baseline).unwrap(),
    ));
    report.document["collection"]["finished_at"] = "2026-11-06T21:00:00Z".into();
    crate::calculations::attach_checked(&mut report.document, &query, &mut Unbounded).unwrap();
    let rendered = super::text(&report, View::Stats, false, false);
    assert!(rendered.contains("sample_not_newer") && rendered.contains("0/1"));
    report.document["calculations"]["rows"][0]["label"] = "untrusted\n\u{1b}[31m".into();
    let rendered = super::text(&report, View::Stats, false, false);
    assert!(rendered.contains("untrusted\\n\\u{1b}[31m"));
    assert!(!rendered.contains('\u{1b}'));
    let cancel = CancellationToken::new();
    cancel.cancel();
    assert!(write_text(Vec::new(), &report, View::Stats, false, false, &cancel).is_err());
    assert!(for_each_csv_row(&report.document, &cancel, |_| Ok(())).is_err());
}
macro_rules! scenario {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../examples/contract/", $name, "/report.json")),
            [
                include_str!(concat!("../../examples/contract/", $name, "/tree.txt")),
                include_str!(concat!("../../examples/contract/", $name, "/table.txt")),
                include_str!(concat!("../../examples/contract/", $name, "/summary.txt")),
                include_str!(concat!("../../examples/contract/", $name, "/issues.txt")),
            ],
        )
    };
}

#[test]
fn all_contract_views_render_from_report_data() {
    for (name, document, expected) in [
        scenario!("healthy"),
        scenario!("shared-rwx"),
        scenario!("partial-permissions"),
        scenario!("missing-stale"),
        scenario!("empty"),
        scenario!("unknown-selection"),
        scenario!("field-pressure"),
        scenario!("ambiguous-critical"),
        scenario!("terminating-consumer"),
    ] {
        let report = Report {
            document: serde_json::from_str(document).unwrap(),
            exit: Exit::Success,
            strict_conflict: (name == "ambiguous-critical").then_some(Severity::Critical),
        };
        for (index, view) in [View::Tree, View::Table, View::Summary, View::Issues]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                text(&report, view, view == View::Table, false),
                expected[index],
                "{name}: {view:?}"
            );
        }
    }
}

#[test]
fn csv_schema_preserves_exact_values_nulls_and_zero() {
    let mut report: Value =
        serde_json::from_str(include_str!("../../examples/contract/healthy/report.json")).unwrap();
    report["records"][0]["requested_bytes"] = "18446744073709551615".into();
    report["records"][0]["filesystem"]["used_bytes"] = "0".into();
    report["records"][0]["inodes"]["inodes_free"] = Value::Null;
    let rows = csv_rows(&report);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), CSV_HEADER.len());
    assert_eq!(rows[0][9], "18446744073709551615");
    assert_eq!(rows[0][13], "0");
    assert_eq!(rows[0][18], "");
    assert_eq!(rows[0][22], "kubelet");
    report["records"] = serde_json::json!([]);
    assert!(csv_rows(&report).is_empty());
}

#[test]
fn terminal_controls_and_color_policy_are_explicit() {
    assert_eq!(
        escape("a\u{1b}[31m\n\r\tb\u{202e}"),
        "a\\u{1b}[31m\\n\\r\\tb\\u{202e}"
    );
    assert!(!use_color(Color::Auto, false, false));
    assert!(!use_color(Color::Auto, true, true));
    assert!(use_color(Color::Auto, true, false));
    assert!(use_color(Color::Always, false, true));
    assert!(!use_color(Color::Never, true, false));
    let mut report = Report {
        document: serde_json::from_str(include_str!(
            "../../examples/contract/field-pressure/report.json"
        ))
        .unwrap(),
        exit: Exit::Findings,
        strict_conflict: None,
    };
    report.document["records"][0]["name"] = "bad\u{1b}[31m\nname".into();
    let plain = text(&report, View::Issues, true, false);
    assert!(!plain.contains('\u{1b}'));
    assert!(plain.contains("\\u{1b}"));
    let colored = text(&report, View::Issues, false, true);
    assert!(colored.contains("\u{1b}[31mcritical\u{1b}[0m"));
    let mut json = Vec::new();
    write_json(&mut json, &report.document).unwrap();
    assert_eq!(json.last(), Some(&b'\n'));
    assert!(!json.contains(&27));
    assert_eq!(
        serde_json::from_slice::<Value>(&json).unwrap(),
        report.document
    );
}

#[test]
fn output_failures_are_returned_including_closed_pipes() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assert!(write_json(Closed, &serde_json::json!({})).is_err());
}

#[test]
fn no_usage_columns_and_declared_block_init_details() {
    let mut report = Report {
        document: serde_json::from_str(include_str!("../../examples/contract/healthy/report.json"))
            .unwrap(),
        exit: Exit::Success,
        strict_conflict: None,
    };
    report.document["query"]["utilization"] = false.into();
    report.document["relationships"][0]["mounts"][0]["container_kind"] = "init".into();
    report.document["relationships"][0]["mounts"][0]["kind"] = "block".into();
    let rendered = text(&report, View::Table, true, false);
    assert!(!rendered.contains("FS-CAP"));
    assert!(rendered.contains("Metrics: not requested"));
    assert!(rendered.contains("Init container: app"));
    assert!(rendered.contains("Device: /var/lib/data"));
    assert_eq!(iec(&Value::from("1536")), "1.5 KiB");
    assert_eq!(iec(&Value::from("18446744073709551615")), "16 EiB");
}

struct Budget {
    remaining: usize,
    steps: usize,
}
impl Checkpoint for Budget {
    type Error = ();
    fn step(&mut self) -> Result<(), ()> {
        self.remaining = self.remaining.checked_sub(1).ok_or(())?;
        self.steps += 1;
        Ok(())
    }
}

fn large_report(count: usize) -> Report {
    let mut document: Value =
        serde_json::from_str(include_str!("../../examples/contract/healthy/report.json")).unwrap();
    let record = document["records"][0].clone();
    let edge = document["relationships"][0].clone();
    let mut records = vec![];
    let mut edges = vec![];
    for index in 0..count {
        let mut record = record.clone();
        record["id"] = format!("pvc:claim-{index}").into();
        record["uid"] = format!("claim-{index}").into();
        record["name"] = format!("claim-{index}").into();
        let mut edge = edge.clone();
        edge["record_id"] = record["id"].clone();
        records.push(record);
        edges.push(edge);
    }
    document["records"] = Value::Array(records);
    document["relationships"] = Value::Array(edges);
    Report {
        document,
        exit: Exit::Success,
        strict_conflict: None,
    }
}

#[test]
fn large_and_nested_rendering_work_is_interruptible() {
    let report = large_report(1000);
    for view in [View::Tree, View::Table, View::Summary, View::Issues] {
        assert!(
            text_checked(
                &report,
                view,
                true,
                false,
                &mut Budget {
                    remaining: 64,
                    steps: 0
                }
            )
            .is_err()
        );
    }
    let mut out = String::new();
    assert!(
        declared(
            &mut out,
            &report.document,
            &mut Budget {
                remaining: 64,
                steps: 0
            }
        )
        .is_err()
    );
    let mut group = report.document["groups"][0].clone();
    group["children"] = serde_json::json!([]);
    group["member_ids"] = serde_json::json!(
        (0..1000)
            .map(|index| format!("pvc:claim-{index}"))
            .collect::<Vec<_>>()
    );
    assert!(
        tree(
            &mut group_table("STORAGE", true),
            &group,
            "",
            "",
            &TextContext {
                records: BTreeMap::new(),
                utilization: true,
                units: Unit::Auto,
                color: false
            },
            &mut Budget {
                remaining: 64,
                steps: 0
            }
        )
        .is_err()
    );
    let mut totals = report.document["summary"].clone();
    totals["phase_counts"] = Value::Object(
        (0..1000)
            .map(|index| (format!("phase-{index}"), Value::from(1)))
            .collect(),
    );
    assert!(
        summary_row(
            &mut group_table("GROUP", true),
            "ROOT",
            &totals,
            &TextContext {
                records: BTreeMap::new(),
                utilization: true,
                units: Unit::Auto,
                color: false
            },
            &mut Budget {
                remaining: 64,
                steps: 0
            }
        )
        .is_err()
    );
    assert!(
        visit_csv_rows(
            &report.document,
            &mut Budget {
                remaining: 64,
                steps: 0
            },
            |_| Ok(())
        )
        .is_err()
    );
    let cancel = CancellationToken::new();
    cancel.cancel();
    let mut bytes = vec![];
    assert!(write_text(&mut bytes, &report, View::Tree, true, false, &cancel).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn wide_rendering_indexes_relationships_and_scales_with_records_and_edges() {
    let report = large_report(1000);
    let mut control = Budget {
        remaining: usize::MAX,
        steps: 0,
    };
    let mut rendered = String::new();
    declared(&mut rendered, &report.document, &mut control).unwrap();
    assert!(
        control.steps <= 8000,
        "relationship scanning grew beyond a linear pass: {}",
        control.steps
    );
    assert_eq!(rendered.matches("PV:").count(), 1000);
    assert_eq!(rendered.matches("Pod:").count(), 1000); // two declared mounts per edge
    assert!(rendered.contains("demo/claim-999"));
}

#[test]
fn csv_rows_stream_and_stop_on_callback_failure_or_cancellation() {
    let report = large_report(1000);
    let cancel = CancellationToken::new();
    let mut received = 0;
    let error = for_each_csv_row(&report.document, &cancel, |_| {
        received += 1;
        Err(io::ErrorKind::BrokenPipe.into())
    })
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    assert_eq!(received, 1);
    received = 0;
    assert!(
        for_each_csv_row(&report.document, &cancel, |row| {
            assert_eq!(row.len(), CSV_HEADER.len());
            received += 1;
            if received == 20 {
                cancel.cancel();
            }
            Ok(())
        })
        .is_err()
    );
    assert!(
        (20..=84).contains(&received),
        "cancellation escaped the checkpoint allowance: {received}"
    );
    let mut after = 0;
    assert!(
        for_each_csv_row(&report.document, &cancel, |_| {
            after += 1;
            Ok(())
        })
        .is_err()
    );
    assert_eq!(after, 0);
}

#[test]
fn human_tables_align_numbers_keep_namespace_identity_and_round_only_display() {
    let mut report = Report {
        document: serde_json::from_str(include_str!("../../examples/contract/healthy/report.json"))
            .unwrap(),
        exit: Exit::Success,
        strict_conflict: None,
    };
    report.document["collection"]["scope"]["all_namespaces"] = true.into();
    let mut second = report.document["records"][0].clone();
    second["namespace"] = "production".into();
    second["provisioned_bytes"] = "1073741824".into();
    report.document["records"]
        .as_array_mut()
        .unwrap()
        .push(second);
    let rendered = text(&report, View::Table, false, false);
    assert!(rendered.contains("demo/data") && rendered.contains("production/data"));
    let header = rendered.lines().find(|l| l.starts_with("PVC")).unwrap();
    let first = rendered
        .lines()
        .find(|l| l.starts_with("demo/data "))
        .unwrap();
    let second = rendered
        .lines()
        .find(|l| l.starts_with("production/data "))
        .unwrap();
    let start = header.find("PROVISIONED").unwrap();
    let end = start + "PROVISIONED".len();
    assert_eq!(
        first[..end].trim_end().rsplit("  ").next().unwrap().trim(),
        "100 GiB"
    );
    assert_eq!(
        second[..end].trim_end().rsplit("  ").next().unwrap().trim(),
        "1 GiB"
    );
    assert!(rendered.contains("Fresh"));
    assert!(!rendered.contains("physical_total=") && !rendered.contains("[metrics:"));
    assert_eq!(percent(&serde_json::json!(60.132122)), "60.1%");
    assert_eq!(iec(&Value::from("62671097856")), "58.4 GiB");
    assert_eq!(iec(&Value::from("0")), "0 B");
    assert_eq!(iec(&Value::Null), "--");
    assert_eq!(
        report.document["records"][0]["filesystem"]["used_percent"],
        40.0
    );
}

#[test]
fn terminal_metric_labels_preserve_partial_stale_block_and_conflicting_states() {
    let base: Value =
        serde_json::from_str(include_str!("../../examples/contract/healthy/report.json")).unwrap();
    let mut metric = base["records"][0]["inodes"].clone();
    for (state, expected) in [
        ("stale", "10.0% (stale)"),
        ("uncertain", "10.0% (conflicting)"),
        ("ok", "10.0%"),
        ("not_applicable", "n/a"),
    ] {
        metric["status"] = state.into();
        assert_eq!(inode_percent(&metric), expected);
    }
    metric["used_percent"] = Value::Null;
    metric["status"] = "invalid".into();
    assert_eq!(inode_percent(&metric), "--");
    for (state, reason, expected) in [
        ("partial", "missing_field", "Partial"),
        ("forbidden", "forbidden", "Access denied"),
        ("timeout", "timeout", "Timed out"),
        ("missing", "no_live_consumer", "No consumer"),
        ("unavailable", "time_skew", "Time skew"),
        ("unavailable", "overlapping_filesystem", "Shared storage"),
        ("timestamp_unknown", "no_timestamp", "No timestamp"),
        ("identity_uncertain", "identity_uncertain", "Unverified"),
    ] {
        metric["status"] = state.into();
        metric["reason"] = reason.into();
        assert_eq!(metric_status(&metric), expected);
    }
}

#[test]
fn stats_distinguishes_inapplicable_and_unknown_filesystem_percentages() {
    let report = serde_json::json!({"calculations":{"rows":[
        {"label":"block-only","totals":{"filesystem":{"status":"not_applicable"}}},
        {"label":"unobserved","totals":{"filesystem":{"status":"unavailable"}}}
    ]}});
    let mut out = String::new();
    statistics::statistics_text(&mut out, &report, true, false, &mut Unbounded).unwrap();
    assert_eq!(out.matches("Key: -- means unknown").count(), 1);
    let usage = out.split_once("Reported filesystem usage").unwrap().1;
    for (label, expected) in [("block-only", "n/a"), ("unobserved", "--")] {
        let row = usage
            .lines()
            .find(|line| line.trim_start().starts_with(label))
            .unwrap();
        assert_eq!(row.split_whitespace().nth(4), Some(expected));
    }
}
