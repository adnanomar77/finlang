(** FinLang Syntax - AST, Values, Types. Coq M1. *)
From Stdlib Require Import Arith Bool String List.

Inductive Currency := USD | EUR.
Inductive SourceId := FeedA | FeedB | NamedSrc (s : string).
Inductive PolicyId := PriceBounds | NamedPol (s : string).
Inductive AssetKind := Money (c : Currency).
Inductive BinOp := Add | Sub | Mul | Div | Lt | Gt | Le | Ge | Eq.

Inductive Expr :=
| EUnit
| EInt (n : nat)
| EMoney (minor : nat) (c : Currency) (scale : nat)
| EBool (b : bool)
| EBinary (op : BinOp) (l r : Expr)
| EIf (c t e : Expr)
| ETransfer (from to : string) (asset : Expr)
| EMint (account : string) (amount : Expr)
| EOracleRead (feed : SourceId)
| EValidate (oracle : Expr) (policy : PolicyId)
| EToAmount (verified : Expr)
| ELet (name : string) (value body : Expr)
| EVar (name : string)
| ECreateLoan (borrower pool loan_id : string) (amt : Expr)
              (coll_asset : string) (coll_val : Expr) (ratio : nat)
| ERepay (borrower pool : string) (loan payment : Expr)
| EPriceUpdate (loan : Expr) (new_price : Expr)
| ELiquidate (loan : Expr)
| ECall (f : Expr) (args : list Expr)
| EFunction (params : list string) (body : Expr)
| EPolicyDef (name param : string) (pred body : Expr).

Inductive LoanStatus := ActiveSafe | Liquidatable | Closed.

Record FinancialState := mkState {
  balances       : list (string * nat);
  assets         : list (string * string);
  receivables    : list (string * nat);
  debts          : list (string * nat);
  collaterals    : list (string * nat);
  loan_status    : list (string * LoanStatus);
  required_ratio : list (string * nat);
  asset_value    : list (string * nat)
}.


