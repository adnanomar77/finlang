use finlang_core::{
    bytecode::{compile as compile_bytecode, Vm},
    compiler::compile_source,
    state::{FinancialState, LoanStatus},
};
use std::io::{self, Write};

fn ask(label: &str) -> String {
    print!("{}: ", label);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn print_result(state: &FinancialState, borrower: &str, lender_pool: &str, loan_id: &str) {
    println!();
    println!("=== Loan Execution Result ===");
    println!();

    let debt = state.debts.get(loan_id).copied().unwrap_or(0);
    let collateral = state.collaterals.get(loan_id).copied().unwrap_or(0);
    let ratio = state.collateral_ratio(loan_id).unwrap_or(0.0);

    let status = match state.loan_status.get(loan_id) {
        Some(LoanStatus::ActiveSafe) => "ActiveSafe",
        Some(LoanStatus::Liquidatable) => "Liquidatable",
        Some(LoanStatus::Closed) => "Closed",
        None => "Unknown",
    };

    println!("+----------------------+----------------------+");
    println!("| Field                | Value                |");
    println!("+----------------------+----------------------+");
    println!("| Borrower             | {:<20} |", borrower);
    println!("| Lender Pool          | {:<20} |", lender_pool);
    println!("| Loan ID              | {:<20} |", loan_id);
    println!(
        "| Borrower Balance     | {:<20} |",
        state.get_balance(borrower)
    );
    println!(
        "| Lender Pool Balance  | {:<20} |",
        state.get_balance(lender_pool)
    );
    println!("| Debt                 | {:<20} |", debt);
    println!("| Collateral Value     | {:<20} |", collateral);
    println!("| Collateral Ratio     | {:<20.4} |", ratio);
    println!("| Loan Status           | {:<20} |", status);
    println!("+----------------------+----------------------+");
}

fn create_loan_form() {
    println!();
    println!("=== Create Loan ===");
    println!();

    let borrower = ask("Borrower");
    let lender_pool = ask("Lender Pool");
    let loan_id = ask("Loan ID");
    let amount_input = ask("Amount");
    let collateral_asset = ask("Collateral Asset");
    let collateral_value_input = ask("Collateral Value");
    let required_ratio_input = ask("Required Ratio");

    let amount: u64 = match amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Amount must be an integer.");
            return;
        }
    };

    let collateral_value: u64 = match collateral_value_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Collateral Value must be an integer.");
            return;
        }
    };

    let required_ratio: f64 = match required_ratio_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Required Ratio must be a number.");
            return;
        }
    };

    println!();
    println!("Compiling FinLang loan operation...");

    let source = format!(
        "createLoan({}, {}, {}, \
         toAmount(validate(oracleRead(feedA), PriceBounds)), {}, \
         toAmount(validate(oracleRead(feedB), PriceBounds)), {})",
        borrower, lender_pool, loan_id, collateral_asset, required_ratio
    );

    let compiled = match compile_source(&source) {
        Ok(value) => value,
        Err(error) => {
            println!();
            println!("Compile Error:");
            println!("{}", error);
            return;
        }
    };

    let mut state = FinancialState::new();

    state.set_balance(&lender_pool, 1_000_000);
    state.set_balance(&borrower, 0);
    state.set_balance("liquidation_pool", 0);
    state.set_balance("surplus_pool", 0);

    state
        .assets
        .insert(collateral_asset.clone(), borrower.clone());

    let mut runtime = Vm::new();

    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedA, amount);
    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedB, collateral_value);

    let bytecode = compile_bytecode(&compiled.typed_ast);

    match runtime.execute(&bytecode, &mut state) {
        Ok(value) => {
            println!();
            println!("Execution successful.");
            println!("VM result: {:?}", value);

            print_result(&state, &borrower, &lender_pool, &loan_id);
        }

        Err(error) => {
            println!();
            println!("Runtime Error:");
            println!("{}", error);
        }
    }
}

fn repay_form() {
    println!();
    println!("=== Repay Loan ===");
    println!();

    let borrower = ask("Borrower");
    let lender_pool = ask("Lender Pool");
    let loan_id = ask("Loan ID");
    let amount_input = ask("Loan Amount");
    let collateral_asset = ask("Collateral Asset");
    let collateral_value_input = ask("Collateral Value");
    let required_ratio_input = ask("Required Ratio");
    let payment_input = ask("Payment");

    let amount: u64 = match amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Loan Amount must be an integer.");
            return;
        }
    };

    let collateral_value: u64 = match collateral_value_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Collateral Value must be an integer.");
            return;
        }
    };

    let required_ratio: f64 = match required_ratio_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Required Ratio must be a number.");
            return;
        }
    };

    let payment: u64 = match payment_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Payment must be an integer.");
            return;
        }
    };

    println!();
    println!("Compiling FinLang repay operation...");

    let source = format!(
        "let loan1 = createLoan({}, {}, {}, \
         toAmount(validate(oracleRead(feedA), PriceBounds)), {}, \
         toAmount(validate(oracleRead(feedB), PriceBounds)), {}) \
         in repay({}, {}, loan1, {})",
        borrower,
        lender_pool,
        loan_id,
        collateral_asset,
        required_ratio,
        borrower,
        lender_pool,
        payment
    );

    let compiled = match compile_source(&source) {
        Ok(value) => value,
        Err(error) => {
            println!();
            println!("Compile Error:");
            println!("{}", error);
            return;
        }
    };

    let mut state = FinancialState::new();

    state.set_balance(&lender_pool, 1_000_000);
    state.set_balance(&borrower, 0);
    state.set_balance("liquidation_pool", 0);
    state.set_balance("surplus_pool", 0);

    state
        .assets
        .insert(collateral_asset.clone(), borrower.clone());

    let mut runtime = Vm::new();

    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedA, amount);
    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedB, collateral_value);

    let bytecode = compile_bytecode(&compiled.typed_ast);

    match runtime.execute(&bytecode, &mut state) {
        Ok(value) => {
            println!();
            println!("Execution successful.");
            println!("VM result: {:?}", value);

            println!();
            println!("=== Repay Execution Result ===");
            println!();

            println!("Borrower Balance: {}", state.get_balance(&borrower));
            println!("Lender Pool Balance: {}", state.get_balance(&lender_pool));
            println!("Loan ID: {}", loan_id);
            println!("Payment: {}", payment);
            println!(
                "Remaining Debt: {}",
                state.debts.get(&loan_id).copied().unwrap_or(0)
            );
            println!("Loan Status: {:?}", state.loan_status.get(&loan_id));
        }

        Err(error) => {
            println!();
            println!("Runtime Error:");
            println!("{}", error);
        }
    }
}

fn price_update_form() {
    println!();
    println!("=== Price Update ===");
    println!();

    let borrower = ask("Borrower");
    let lender_pool = ask("Lender Pool");
    let loan_id = ask("Loan ID");
    let amount_input = ask("Loan Amount");
    let collateral_asset = ask("Collateral Asset");
    let collateral_value_input = ask("Collateral Value");
    let required_ratio_input = ask("Required Ratio");
    let new_price_input = ask("New Collateral Value");

    let amount: u64 = match amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Loan Amount must be an integer.");
            return;
        }
    };

    let collateral_value: u64 = match collateral_value_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Collateral Value must be an integer.");
            return;
        }
    };

    let required_ratio: f64 = match required_ratio_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: Required Ratio must be a number.");
            return;
        }
    };

    let new_price: u64 = match new_price_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Error: New Collateral Value must be an integer.");
            return;
        }
    };

    println!();
    println!("Compiling FinLang price update operation...");

    let source = format!(
        "let loan1 = createLoan({}, {}, {}, \
         toAmount(validate(oracleRead(feedA), PriceBounds)), {}, \
         toAmount(validate(oracleRead(feedB), PriceBounds)), {}) \
         in priceUpdate(loan1, {})",
        borrower, lender_pool, loan_id, collateral_asset, required_ratio, new_price
    );

    let compiled = match compile_source(&source) {
        Ok(value) => value,
        Err(error) => {
            println!();
            println!("Compile Error:");
            println!("{}", error);
            return;
        }
    };

    let mut state = FinancialState::new();

    state.set_balance(&lender_pool, 1_000_000);
    state.set_balance(&borrower, 0);
    state.set_balance("liquidation_pool", 0);
    state.set_balance("surplus_pool", 0);

    state
        .assets
        .insert(collateral_asset.clone(), borrower.clone());

    let mut runtime = Vm::new();

    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedA, amount);
    runtime.set_oracle_value(finlang_core::ast::SourceId::FeedB, collateral_value);

    let bytecode = compile_bytecode(&compiled.typed_ast);

    match runtime.execute(&bytecode, &mut state) {
        Ok(value) => {
            println!();
            println!("Execution successful.");
            println!("VM result: {:?}", value);

            println!();
            println!("=== Price Update Result ===");
            println!();

            println!("Loan ID: {}", loan_id);
            println!("Old Collateral Value: {}", collateral_value);
            println!("New Collateral Value: {}", new_price);
            println!(
                "Collateral Ratio: {:.4}",
                state.collateral_ratio(&loan_id).unwrap_or(0.0)
            );
            println!("Loan Status: {:?}", state.loan_status.get(&loan_id));
        }

        Err(error) => {
            println!();
            println!("Runtime Error:");
            println!("{}", error);
        }
    }
}

pub fn run_form() {
    println!("Select operation:");
    println!("1. Mint");
    println!("2. Transfer Asset");
    println!("3. Create Loan");
    println!("4. Repay");
    println!("5. Price Update");
    println!("6. Liquidate");

    print!("Choice: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    match input.trim() {
        "1" => println!("Selected: Mint"),
        "2" => println!("Selected: Transfer Asset"),
        "3" => create_loan_form(),
        "4" => repay_form(),
        "5" => price_update_form(),
        "6" => println!("Selected: Liquidate"),
        _ => println!("Invalid choice"),
    }
}
