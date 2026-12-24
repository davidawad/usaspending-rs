//! `usaspending` CLI: every endpoint as `usaspending <group> <endpoint>`.

use std::time::Duration;

use clap::{Arg, ArgAction, ArgMatches, Command};
use serde_json::{Map, Value};
use usaspending::{endpoint, Client, Endpoint, Method, Status, ENDPOINTS, GROUPS};

fn endpoint_command(e: &'static Endpoint) -> Command {
    let mut about = format!("{} {}  {}", e.method, e.path, e.title);
    if e.status != Status::Live {
        about.push_str(&format!(" [{}]", e.status.as_str()));
    }
    let mut c = Command::new(e.name).about(about);
    c = e.path_params.iter().fold(c, |c, p| {
        c.arg(Arg::new(*p).required(true).help(format!("path parameter {p}")))
    });
    c.arg(
        Arg::new("json")
            .long("json")
            .value_name("BODY|@FILE|-")
            .help("JSON body (POST) or query object (GET): inline, @file, or - for stdin"),
    )
    .arg(
        Arg::new("set")
            .long("set")
            .short('s')
            .value_name("KEY=VALUE")
            .action(ArgAction::Append)
            .help("set a top-level field (VALUE parsed as JSON, else string); merges over --json"),
    )
    .arg(
        Arg::new("example")
            .long("example")
            .action(ArgAction::SetTrue)
            .help("use the contract's example body/path values"),
    )
    .arg(
        Arg::new("pages")
            .long("pages")
            .value_name("N")
            .value_parser(clap::value_parser!(usize))
            .help("follow pagination for up to N pages (0 = all); prints one JSON document per page"),
    )
    .after_help(params_help(e))
}

fn params_help(e: &Endpoint) -> String {
    let mut s = String::new();
    if !e.query_params.is_empty() {
        s.push_str(&format!("Query fields: {}\n", e.query_params.join(", ")));
    }
    if !e.body_params.is_empty() {
        s.push_str(&format!("Body fields: {}\n", e.body_params.join(", ")));
    }
    if let Some(c) = e.contract {
        s.push_str(&format!("Contract: contracts/{c}\n"));
    }
    s
}

fn cli() -> Command {
    let groups = GROUPS.iter().map(|g| {
        let eps = ENDPOINTS.iter().filter(|e| e.group == *g).map(endpoint_command);
        Command::new(*g)
            .about(format!("{g} endpoints"))
            .subcommand_required(true)
            .subcommands(eps)
    });
    Command::new("usaspending")
        .about("Call any USAspending.gov API endpoint; prints JSON")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg(
            Arg::new("base-url")
                .long("base-url")
                .global(true)
                .env("USASPENDING_BASE_URL")
                .default_value(usaspending::DEFAULT_BASE_URL),
        )
        .arg(
            Arg::new("interval-ms")
                .long("interval-ms")
                .global(true)
                .env("USASPENDING_INTERVAL_MS")
                .default_value("500")
                .value_parser(clap::value_parser!(u64))
                .help("minimum milliseconds between requests"),
        )
        .arg(
            Arg::new("compact")
                .long("compact")
                .global(true)
                .action(ArgAction::SetTrue)
                .help("print compact JSON"),
        )
        .subcommand(
            Command::new("endpoints")
                .about("List every endpoint (method, path, group, name, status)")
                .arg(Arg::new("json").long("json").action(ArgAction::SetTrue)),
        )
        .subcommand(
            Command::new("call")
                .about("Raw call: usaspending call GET /api/v2/references/toptier_agencies/")
                .arg(Arg::new("method").required(true))
                .arg(Arg::new("path").required(true))
                .arg(Arg::new("json").long("json").value_name("BODY|@FILE|-")),
        )
        .subcommands(groups)
}

fn read_json(arg: &str) -> Result<Value, String> {
    let text = match arg {
        "-" => std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?,
        a if a.starts_with('@') => std::fs::read_to_string(&a[1..]).map_err(|e| format!("{}: {e}", &a[1..]))?,
        a => a.to_string(),
    };
    serde_json::from_str(&text).map_err(|e| format!("invalid JSON: {e}"))
}

fn request_value(e: &Endpoint, m: &ArgMatches) -> Result<Value, String> {
    let base = match (m.get_one::<String>("json"), m.get_flag("example"), e.example_body) {
        (Some(j), _, _) => read_json(j)?,
        (None, true, Some(ex)) => {
            serde_json::from_str(ex).map_err(|err| format!("contract example is not JSON: {err}"))?
        }
        _ => Value::Object(Map::new()),
    };
    let mut obj = match base {
        Value::Object(o) => o,
        other => return Ok(other),
    };
    for kv in m.get_many::<String>("set").into_iter().flatten() {
        let (k, v) = kv
            .split_once('=')
            .ok_or_else(|| format!("--set wants KEY=VALUE, got {kv}"))?;
        obj.insert(
            k.to_string(),
            serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.to_string())),
        );
    }
    Ok(Value::Object(obj))
}

fn print(v: &Value, compact: bool) {
    let s = if compact {
        serde_json::to_string(v)
    } else {
        serde_json::to_string_pretty(v)
    };
    println!("{}", s.unwrap_or_default());
}

async fn run(m: ArgMatches) -> Result<(), String> {
    let compact = m.get_flag("compact");
    let client = Client::builder()
        .base_url(m.get_one::<String>("base-url").cloned().unwrap_or_default())
        .min_interval(Duration::from_millis(*m.get_one::<u64>("interval-ms").unwrap_or(&500)))
        .build()
        .map_err(|e| e.to_string())?;
    match m.subcommand() {
        Some(("endpoints", sm)) => {
            if sm.get_flag("json") {
                let rows: Vec<Value> = ENDPOINTS
                    .iter()
                    .map(|e| {
                        serde_json::json!({"group": e.group, "name": e.name, "method": e.method.as_str(), "path": e.path,
                        "title": e.title, "status": e.status.as_str(), "contract": e.contract,
                        "path_params": e.path_params, "query_params": e.query_params, "body_params": e.body_params})
                    })
                    .collect();
                print(&Value::Array(rows), compact);
            } else {
                for e in ENDPOINTS {
                    println!(
                        "{:<6} {:<90} {} {}  {}",
                        e.method.as_str(),
                        e.path,
                        e.group,
                        e.name,
                        e.status.as_str()
                    );
                }
                println!("{} endpoints", ENDPOINTS.len());
            }
            Ok(())
        }
        Some(("call", sm)) => {
            let method = match sm
                .get_one::<String>("method")
                .map(|s| s.to_ascii_uppercase())
                .as_deref()
            {
                Some("GET") => Method::Get,
                Some("POST") => Method::Post,
                Some("PUT") => Method::Put,
                Some("PATCH") => Method::Patch,
                Some("DELETE") => Method::Delete,
                other => return Err(format!("unknown method {other:?}")),
            };
            let path = sm.get_one::<String>("path").cloned().unwrap_or_default();
            let body = sm
                .get_one::<String>("json")
                .map(String::as_str)
                .map(read_json)
                .transpose()?;
            let (query, body) = match method {
                Method::Get => (
                    body.as_ref().map(usaspending::client::query_pairs).unwrap_or_default(),
                    None,
                ),
                _ => (Vec::new(), Some(body.unwrap_or_else(|| Value::Object(Map::new())))),
            };
            let v: Value = client
                .request_json(method, &path, &query, body.as_ref())
                .await
                .map_err(|e| e.to_string())?;
            print(&v, compact);
            Ok(())
        }
        Some((group, gm)) => {
            let (name, em) = gm.subcommand().ok_or("missing endpoint")?;
            let e = endpoint::find(group, name).map_err(|e| e.to_string())?;
            let use_example = em.get_flag("example");
            let path: Vec<(&str, &str)> = e
                .path_params
                .iter()
                .map(|p| {
                    let v = em
                        .get_one::<String>(p)
                        .map(String::as_str)
                        .filter(|v| !(use_example && *v == "-"));
                    let ex = e.example_path.iter().find(|(k, _)| k == p).map(|(_, v)| *v);
                    (*p, v.or(ex).unwrap_or(""))
                })
                .collect();
            let req = request_value(e, em)?;
            let is_get = e.method == Method::Get;
            match em.get_one::<usize>("pages") {
                Some(n) => {
                    let pages = client.pages(e, &path, req);
                    let mut pages = if *n == 0 { pages } else { pages.max_pages(*n) };
                    while let Some(p) = pages.next().await {
                        print(&p.map_err(|e| e.to_string())?, true);
                    }
                }
                None => {
                    let v = if is_get {
                        client.call(e, &path, Some(&req), None).await
                    } else {
                        client.call(e, &path, None, Some(&req)).await
                    }
                    .map_err(|e| e.to_string())?;
                    print(&v, compact);
                }
            }
            Ok(())
        }
        None => Err("no command".into()),
    }
}

#[tokio::main]
async fn main() {
    if let Err(e) = run(cli().get_matches()).await {
        eprintln!("usaspending: {e}");
        std::process::exit(1);
    }
}
