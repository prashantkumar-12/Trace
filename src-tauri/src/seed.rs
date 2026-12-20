use rusqlite::{params, Connection, Result};

use crate::db;

struct SeedTicket {
    id: &'static str,
    title: &'static str,
    summary: &'static str,
    status: &'static str,
    reporter: &'static str,
    component: &'static str,
    created: &'static str,
    historical_issue: &'static str,
    files: &'static [(&'static str, &'static str, i64, i64)],
    pipelines: &'static [(&'static str, &'static str, &'static str)],
    signals: &'static [&'static str],
    notices: &'static [&'static str],
}

const TICKETS: &[SeedTicket] = &[
    SeedTicket {
        id: "DATA-142",
        title: "Orders - Schema Level Changes",
        summary: "Backfill order line data from May 2026 to current date. Add new column discount_value_usd and update target mapping for the sales schema.",
        status: "In Progress",
        reporter: "Jordan Lee",
        component: "Warehouse / Sales",
        created: "2026-07-06",
        historical_issue: "",
        files: &[
            ("pipeline-dags", "dags/sales/orders/create_stg_fct_orders.sql", 120, 4),
            ("pipeline-dags", "dags/sales/orders/load_fct_orders.sql", 45, 2),
            ("pipeline-dags", "dags/sales/orders/reprocess_fct_orders.sql", 18, 0),
            ("warehouse-schema", "sql/etl/sales/fct_orders.sql", 32, 1),
            ("warehouse-schema", "sql/reject/sales_orders.sql", 10, 0),
            ("etl-mappings", "mappings/sales/orders_mapping.yml", 6, 0),
        ],
        pipelines: &[
            ("sales_orders_fact", "Failed", "2026-07-08 14:32"),
            ("sales_order_lines", "Success", "2026-07-08 12:15"),
            ("agg_sales_revenue", "Success", "2026-07-08 13:05"),
        ],
        signals: &["data_delayed"],
        notices: &["Backfill mentioned", "New column introduced", "External schema referenced"],
    },
    SeedTicket {
        id: "DATA-131",
        title: "Discount Value Support in Orders Fact",
        summary: "Support discount values for order lines. Load discount_value_usd through staging into the fact table.",
        status: "Resolved",
        reporter: "Sam Rivera",
        component: "Warehouse / Sales",
        created: "2026-07-08",
        historical_issue: "Column discount_value_usd did not exist in the target table, causing the load step to fail on first deployment.",
        files: &[
            ("pipeline-dags", "dags/sales/orders/create_stg_fct_orders.sql", 88, 12),
            ("pipeline-dags", "dags/sales/orders/load_fct_orders.sql", 40, 6),
            ("warehouse-schema", "sql/etl/sales/fct_orders.sql", 25, 3),
            ("etl-mappings", "mappings/sales/orders_mapping.yml", 4, 1),
        ],
        pipelines: &[
            ("sales_orders_fact", "Success", "2026-07-09 06:10"),
        ],
        signals: &["production_pipeline_failed", "data_delayed", "no_workaround"],
        notices: &["New column introduced", "Reprocess SQL involved"],
    },
    SeedTicket {
        id: "DATA-118",
        title: "Orders Backfill Issue",
        summary: "Backfill of historical order data produced incomplete rows for a two week window. Reprocess required for affected partitions.",
        status: "Resolved",
        reporter: "Casey Morgan",
        component: "Warehouse / Sales",
        created: "2026-05-21",
        historical_issue: "Backfill window skipped partitions where the source export arrived late; reprocess SQL had to be run manually for the gap.",
        files: &[
            ("pipeline-dags", "dags/sales/orders/reprocess_fct_orders.sql", 30, 8),
            ("pipeline-dags", "dags/sales/orders/load_fct_orders.sql", 12, 2),
        ],
        pipelines: &[
            ("sales_orders_fact", "Success", "2026-05-23 07:40"),
        ],
        signals: &["repeated_failures", "data_delayed"],
        notices: &["Backfill mentioned", "Reprocess SQL involved"],
    },
    SeedTicket {
        id: "DATA-104",
        title: "Missing Discount Value in Reporting Layer",
        summary: "Discount column empty in reporting layer after upstream mapping change. Finance dashboards blocked on revenue reporting.",
        status: "Resolved",
        reporter: "Sam Rivera",
        component: "Warehouse / Sales",
        created: "2026-04-12",
        historical_issue: "Target mapping did not include the discount column after an upstream rename, so the load silently wrote NULLs.",
        files: &[
            ("warehouse-schema", "sql/etl/sales/fct_orders.sql", 15, 4),
            ("pipeline-dags", "dags/sales/orders/load_fct_orders.sql", 9, 3),
        ],
        pipelines: &[
            ("sales_orders_fact", "Success", "2026-04-14 06:00"),
        ],
        signals: &["production_pipeline_failed", "data_delayed", "no_workaround"],
        notices: &["Target mapping updated"],
    },
    SeedTicket {
        id: "DATA-097",
        title: "External Schema Update - Sales",
        summary: "Update external schema definitions for sales lake tables ahead of the order line ingestion work.",
        status: "Resolved",
        reporter: "Riley Chen",
        component: "Warehouse / Sales",
        created: "2026-03-03",
        historical_issue: "",
        files: &[
            ("warehouse-schema", "sql/external/sales_external_schema.sql", 22, 0),
        ],
        pipelines: &[],
        signals: &["development_only"],
        notices: &["External schema referenced"],
    },
    SeedTicket {
        id: "DATA-151",
        title: "Normalise product URLs in catalogue data",
        summary: "Normalise product page URLs in catalogue data before loading into catalogue.dim_product. Normalisation logic lives in helpers/helper_catalogue.py and runs inside the catalogue_load_dimensions DAG.",
        status: "In Progress",
        reporter: "Sam Rivera",
        component: "Warehouse / Catalogue",
        created: "2026-07-28",
        historical_issue: "Source URLs arrive without the https scheme, so the URL check fails at runtime until the scheme is prepended.",
        files: &[
            ("pipeline-dags", "helpers/helper_catalogue.py", 64, 3),
            ("pipeline-dags", "dags/catalogue/load_dim_product.py", 21, 5),
        ],
        pipelines: &[
            ("catalogue_load_dimensions", "Failed", "2026-08-05 05:30"),
        ],
        signals: &["production_pipeline_failed", "data_delayed"],
        notices: &["URL normalisation involved", "Mapping table approach"],
    },
    SeedTicket {
        id: "DATA-149",
        title: "Truncate product_id to 256 characters in checkout and clickstream loads",
        summary: "Malformed source data pushed product_id beyond column length, failing both the checkout and clickstream event pipelines. Truncate at load in both paths and rerun failed DAG runs.",
        status: "Resolved",
        reporter: "Casey Morgan",
        component: "Warehouse / Events",
        created: "2026-07-14",
        historical_issue: "product_id values longer than 256 characters caused load failures in two production pipelines on the same day.",
        files: &[
            ("pipeline-dags", "dags/checkout/load_checkout_events.sql", 8, 2),
            ("pipeline-dags", "dags/clickstream/create_stg_fct_event_union.sql", 6, 2),
        ],
        pipelines: &[
            ("checkout_events", "Success", "2026-07-16 04:20"),
            ("clickstream_event_union", "Success", "2026-07-16 04:55"),
        ],
        signals: &["multiple_pipelines_failing", "repeated_failures", "no_workaround"],
        notices: &["Data quality issue upstream", "Rerun of failed DAG runs required"],
    },
    SeedTicket {
        id: "DATA-137",
        title: "Decommission legacy segment pipeline",
        summary: "Remove legacy segment DAGs and SQL from the pipeline repo, drop the segment schema, external schema and reject table via schema changesets.",
        status: "Resolved",
        reporter: "Riley Chen",
        component: "Warehouse / Decommission",
        created: "2026-06-10",
        historical_issue: "Rollback for the drop changesets had to be left empty, matching an earlier decommission.",
        files: &[
            ("pipeline-dags", "dags/segments/segment_ingest.py", 0, 210),
            ("warehouse-schema", "changelogs/drop_segment_schema.sql", 30, 0),
            ("warehouse-schema", "changelogs/drop_segment_external_schema.sql", 14, 0),
        ],
        pipelines: &[],
        signals: &["development_only", "workaround_available"],
        notices: &["Schema changesets involved", "Shared objects dropped"],
    },
    SeedTicket {
        id: "DATA-145",
        title: "Retire legacy reporting objects from old warehouse cluster",
        summary: "Remove legacy reporting objects across legacy-reporting-sql and legacy-reporting-etl. Strict order: code changes, verify procedures, disable feeds, disable ETL pipeline, then run DROP statements.",
        status: "In Progress",
        reporter: "Riley Chen",
        component: "Warehouse / Decommission",
        created: "2026-07-20",
        historical_issue: "",
        files: &[
            ("legacy-reporting-sql", "sql/reporting/drop_legacy_objects.sql", 40, 0),
            ("legacy-reporting-etl", "etl/reporting/disable_pipeline.py", 4, 60),
        ],
        pipelines: &[],
        signals: &["development_only"],
        notices: &["Safe execution order documented", "DROP statements pending"],
    },
    SeedTicket {
        id: "DATA-122",
        title: "False 'No New Data' alerts for supplier feed DAG",
        summary: "Supplier feed DAG raised No New Data alerts when the month was already ingested. Added a target count check in check_supplier_data_exists to short-circuit the pipeline.",
        status: "Resolved",
        reporter: "Casey Morgan",
        component: "Warehouse / Ingestion",
        created: "2026-05-02",
        historical_issue: "Alert fired because the existence check only looked at the source side and ignored rows already present in the target.",
        files: &[
            ("pipeline-dags", "dags/supplier/check_supplier_data_exists.py", 14, 2),
        ],
        pipelines: &[
            ("supplier_monthly_ingest", "Success", "2026-05-04 03:10"),
        ],
        signals: &["repeated_failures", "workaround_available"],
        notices: &["Alert noise, not data loss", "Shared helpers untouched"],
    },
];

pub fn seed_if_empty(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM tickets", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    for t in TICKETS {
        db::insert_ticket_full(
            conn, t.id, t.title, t.summary, t.status, t.reporter, t.component, t.created,
            t.historical_issue,
        )?;
        for (repo, path, add, rem) in t.files {
            conn.execute(
                "INSERT INTO ticket_files(ticket_id, repo, path, lines_added, lines_removed) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![t.id, repo, path, add, rem],
            )?;
        }
        for (name, status, last_run) in t.pipelines {
            conn.execute(
                "INSERT INTO pipelines(ticket_id, name, status, last_run) VALUES (?1, ?2, ?3, ?4)",
                params![t.id, name, status, last_run],
            )?;
        }
        for s in t.signals {
            conn.execute(
                "INSERT INTO signals(ticket_id, factor) VALUES (?1, ?2)",
                params![t.id, s],
            )?;
        }
        for n in t.notices {
            conn.execute(
                "INSERT INTO notices(ticket_id, label) VALUES (?1, ?2)",
                params![t.id, n],
            )?;
        }
        db::reindex_ticket(conn, t.id)?;
    }

    conn.execute(
        "INSERT INTO sources(kind, path, items, imported_at) VALUES ('Seed data', 'bundled demo dataset (fictional)', ?1, datetime('now'))",
        params![TICKETS.len() as i64],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::init(&conn).unwrap();
        seed_if_empty(&conn).unwrap();
        conn
    }

    #[test]
    fn seeds_every_demo_ticket_once() {
        let conn = seeded();
        seed_if_empty(&conn).unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM tickets", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, TICKETS.len() as i64);
    }

    #[test]
    fn search_finds_related_tickets() {
        let conn = seeded();
        let res = db::search(&conn, "orders discount").unwrap();
        assert!(res.total > 0);
        assert!(res.tickets.iter().any(|t| t.id == "DATA-131"));
    }
}
