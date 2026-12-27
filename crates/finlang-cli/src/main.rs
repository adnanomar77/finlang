use finlang_core::{
    bytecode::{compile as compile_bytecode, Vm},
    compiler::{canonical_debug, compile_source},
    patterns::Transaction,
    rule_program::{classify_at, parse_program, validate_program},
    state::FinancialState,
};
use std::{collections::HashMap, env, fs, process};
mod form;

fn usage() {
    eprintln!("Usage:");
    eprintln!("  finlang <check|compile|format|validate> <file.fin>");
    eprintln!("  finlang run-rules <rules.fin> --id ID --merchant NAME --amount MINOR --executed-at ISO-8601 [--currency CODE] [--date YYYY-MM-DD] [--merchant-id ID] [--flag FLAG]");
    eprintln!("  finlang run <file.fin> [--feedA <value>] [--feedB <value>]");
    eprintln!("  finlang run <file.fin> [--oracle <name> <value>]");
    eprintln!("  finlang run <file.fin> --live");
    eprintln!("  finlang test");
}

fn source(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {}", path, e);
        process::exit(2)
    })
}

fn live_feeds() -> Result<(u64, u64), String> {
    let btc_url = "https://api.coinbase.com/v2/prices/BTC-USD/spot";
    let eth_url = "https://api.coinbase.com/v2/prices/ETH-USD/spot";

    fn fetch_price(url: &str, name: &str) -> Result<u64, String> {
        let response = reqwest::blocking::get(url)
            .map_err(|e| format!("{} oracle request failed: {}", name, e))?;

        if !response.status().is_success() {
            return Err(format!(
                "{} oracle returned HTTP status {}",
                name,
                response.status()
            ));
        }

        let data: serde_json::Value = response
            .json()
            .map_err(|e| format!("invalid {} oracle response: {}", name, e))?;

        let price = data["data"]["amount"]
            .as_str()
            .ok_or_else(|| format!("missing {} price", name))?
            .parse::<f64>()
            .map_err(|e| format!("invalid {} price: {}", name, e))?;

        if price < 0.0 {
            return Err(format!("{} oracle returned a negative price", name));
        }

        Ok(price.round() as u64)
    }

    let btc = fetch_price(btc_url, "BTC")?;
    let eth = fetch_price(eth_url, "ETH")?;

    Ok((btc, eth))
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();

    if command == "--version" || command == "-V" {
        println!("finlang {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if command == "--help" || command == "-h" {
        usage();
        return;
    }

    if command == "form" {
        form::run_form();
        return;
    }

    if command == "test" {
        let status = process::Command::new("cargo")
            .arg("test")
            .status()
            .expect("failed to invoke cargo");

        process::exit(status.code().unwrap_or(1));
    }

    // Ø¨Ø§Ù‚ÙŠ Ø§Ù„ÙƒÙˆØ¯ ÙƒÙ…Ø§ Ù‡Ùˆ
    let path = match args.next() {
        Some(p) => p,
        None => {
            usage();
            process::exit(2);
        }
    };

    let text = source(&path);

    match command.as_str() {
        "check" => match compile_source(&text) {
            Ok(c) => println!("OK: {} ({})", path, c.source_version),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },

        "compile" => match compile_source(&text) {
            Ok(c) => println!("{}", canonical_debug(&c)),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },

        "validate" => {
            let program = match parse_program(&text) {
                Ok(p) => p,
                Err(ds) => {
                    for d in ds {
                        eprintln!("{}", d);
                    }
                    process::exit(1);
                }
            };
            let report = validate_program(&program);
            println!("{}", report.render());
            if report.has_critical_errors() {
                process::exit(1);
            }
        }

        "run-rules" => {
            let program = match parse_program(&text) {
                Ok(p) => p,
                Err(ds) => {
                    for d in ds {
                        eprintln!("{}", d);
                    }
                    process::exit(1);
                }
            };
            let mut id = None;
            let mut merchant = None;
            let mut amount = None;
            let mut category = None;
            let mut executed_at = None;
            let mut currency = "USD".to_string();
            let mut date = None;
            let mut merchant_id = None;
            let mut flags = Vec::new();
            while let Some(arg) = args.next() {
                let value = args.next().unwrap_or_else(|| {
                    eprintln!("missing value for {}", arg);
                    process::exit(2);
                });
                match arg.as_str() {
                    "--id" => id = Some(value),
                    "--merchant" => merchant = Some(value),
                    "--amount" => {
                        amount = Some(value.parse::<i128>().unwrap_or_else(|_| {
                            eprintln!("invalid --amount");
                            process::exit(2);
                        }))
                    }
                    "--category" => category = Some(value),
                    "--executed-at" => executed_at = Some(value),
                    "--currency" => currency = value,
                    "--date" => date = Some(value),
                    "--merchant-id" => merchant_id = Some(value),
                    "--flag" => flags.push(value),
                    _ => {
                        eprintln!("unknown argument: {}", arg);
                        process::exit(2);
                    }
                }
            }
            let transaction = Transaction {
                id: id.unwrap_or_else(|| {
                    eprintln!("--id is required");
                    process::exit(2);
                }),
                merchant: merchant.unwrap_or_else(|| {
                    eprintln!("--merchant is required");
                    process::exit(2);
                }),
                merchant_id,
                amount: amount.unwrap_or_else(|| {
                    eprintln!("--amount is required");
                    process::exit(2);
                }),
                currency,
                date,
                category,
                flags,
                excluded: false,
            };
            let executed_at = executed_at.unwrap_or_else(|| {
                eprintln!("--executed-at is required for reproducible audit records");
                process::exit(2);
            });
            match classify_at(&program, &transaction, &executed_at) {
                Ok((out, explanation, audit)) => {
                    println!("result={:?}", out);
                    println!("{}", explanation.render());
                    println!("{}", audit.render_report());
                }
                Err(e) => {
                    eprintln!("classification: {}", e);
                    process::exit(1);
                }
            }
        }

        "format" => {
            println!("{}", text.trim());
        }

        "run" => {
            let mut feed_a: u64 = 150;
            let mut feed_b: u64 = 200;
            let mut live = false;
            let mut named_oracles: HashMap<String, Vec<u64>> = HashMap::new();

            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--feedA" => {
                        let value = args.next().unwrap_or_else(|| {
                            eprintln!("missing value for --feedA");
                            process::exit(2);
                        });

                        feed_a = value.parse::<u64>().unwrap_or_else(|_| {
                            eprintln!("invalid value for --feedA: {}", value);
                            process::exit(2);
                        });
                    }

                    "--feedB" => {
                        let value = args.next().unwrap_or_else(|| {
                            eprintln!("missing value for --feedB");
                            process::exit(2);
                        });

                        feed_b = value.parse::<u64>().unwrap_or_else(|_| {
                            eprintln!("invalid value for --feedB: {}", value);
                            process::exit(2);
                        });
                    }

                    "--oracle" => {
                        let name = args.next().unwrap_or_else(|| {
                            eprintln!("missing oracle name");
                            process::exit(2);
                        });

                        let value = args.next().unwrap_or_else(|| {
                            eprintln!("missing value for --oracle {}", name);
                            process::exit(2);
                        });

                        let value = value.parse::<u64>().unwrap_or_else(|_| {
                            eprintln!("invalid value for --oracle {}: {}", name, value);
                            process::exit(2);
                        });

                        named_oracles.entry(name).or_default().push(value);
                    }

                    "--live" => {
                        live = true;
                    }

                    _ => {
                        eprintln!("unknown argument: {}", arg);
                        usage();
                        process::exit(2);
                    }
                }
            }

            if live {
                match live_feeds() {
                    Ok((a, b)) => {
                        feed_a = a;
                        feed_b = b;

                        println!("live oracle: FeedA={} FeedB={}", feed_a, feed_b);
                    }

                    Err(e) => {
                        eprintln!("oracle: {}", e);
                        process::exit(1);
                    }
                }
            }

            match compile_source(&text) {
                Ok(c) => {
                    let mut state = FinancialState::new();

                    state.set_balance("pool", 1_000_000);
                    state.set_balance("alice", 0);
                    state.assets.insert("gold".to_string(), "alice".to_string());
                    state.set_balance("liquidation_pool", 0);
                    state.set_balance("surplus_pool", 0);

                    let mut runtime = Vm::new();

                    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedA, feed_a);

                    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedB, feed_b);

                    for (name, values) in named_oracles {
                        for value in values {
                            runtime.set_oracle_value(
                                finlang_core::ast::SourceId::Named(name.clone()),
                                value,
                            );
                        }
                    }

                    let bytecode = compile_bytecode(&c.typed_ast);

                    match runtime.execute(&bytecode, &mut state) {
                        Ok(v) => {
                            println!("result={:?}", v);
                            println!("state={:?}", state);
                        }

                        Err(e) => {
                            eprintln!("runtime: {}", e);
                            process::exit(1);
                        }
                    }
                }

                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }

        _ => {
            usage();
            process::exit(2);
        }
    }
}
