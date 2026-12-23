(** FinLang Semantics - M3.5 Extended small-step. *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax.

Fixpoint assoc_lookup (A : Type) (x : string) (l : list (string * A)) : option A :=
  match l with
  | [] => None
  | (y, v) :: rest =>
      match String.eqb x y with
      | true => Some v
      | false => assoc_lookup A x rest
      end
  end.

Definition get_balance (S : FinancialState) (a : string) : nat :=
  match assoc_lookup nat a (balances S) with
  | Some n => n
  | None => 0
  end.

Definition set_balance (S : FinancialState) (a : string) (n : nat) : FinancialState :=
  mkState ((a, n) :: balances S) (assets S) (receivables S)
           (debts S) (collaterals S) (loan_status S)
           (required_ratio S) (asset_value S).

Fixpoint subst_expr (x : string) (v : Expr) (e : Expr) {struct e} : Expr :=
  match e with
  | EInt n => EInt n
  | EMoney m c s => EMoney m c s
  | EBool b => EBool b
  | EVar y => match String.eqb x y with true => v | false => EVar y end
  | EBinary op l r => EBinary op (subst_expr x v l) (subst_expr x v r)
  | EIf c t f => EIf (subst_expr x v c) (subst_expr x v t) (subst_expr x v f)
  | ETransfer fr to a => ETransfer fr to (subst_expr x v a)
  | EMint a amt => EMint a (subst_expr x v amt)
  | EOracleRead f => EOracleRead f
  | EValidate o p => EValidate (subst_expr x v o) p
  | EToAmount ve => EToAmount (subst_expr x v ve)
  | ELet y val body =>
      match String.eqb x y with
      | true => ELet y (subst_expr x v val) body
      | false => ELet y (subst_expr x v val) (subst_expr x v body)
      end
  | ECreateLoan b p id amt ca cv r =>
      ECreateLoan b p id (subst_expr x v amt) ca (subst_expr x v cv) r
  | ERepay b p l pay =>
      ERepay b p (subst_expr x v l) (subst_expr x v pay)
  | EPriceUpdate l np =>
      EPriceUpdate (subst_expr x v l) (subst_expr x v np)
  | ELiquidate l => ELiquidate (subst_expr x v l)
  | EFunction params body =>
      match existsb (fun p => String.eqb x p) params with
      | true => EFunction params body
      | false => EFunction params (subst_expr x v body)
      end
  | ECall f args =>
      ECall (subst_expr x v f) (map (subst_expr x v) args)
  | EPolicyDef name param pred body =>
      EPolicyDef name param (subst_expr x v pred) (subst_expr x v body)
  end.

Fixpoint subst_many (params : list string) (args : list Expr) (e : Expr) {struct params} : Expr :=
  match params with
  | [] => e
  | p :: ps =>
      match args with
      | [] => e
      | a :: as_ => subst_many ps as_ (subst_expr p a e)
      end
  end.

Inductive value : Expr -> Prop :=
| V_Int : forall n, value (EInt n)
| V_Money : forall m c s, value (EMoney m c s)
| V_Bool : forall b, value (EBool b)
| V_Function : forall params body, value (EFunction params body).

(** M3.5 scope: arithmetic, comparisons (all 5 ops), If, Let, Call,
    Mint, Transfer. Oracle/Validate/ToAmount/UnsafeAssumeTrusted and
    financial ops with state preconditions are excluded; Progress (M5)
    covers this "computable fragment". Call-by-name semantics is used. *)

Inductive step : FinancialState -> Expr -> FinancialState -> Expr -> Prop :=
| E_Add : forall S m1 m2 c s,
    step S (EBinary Add (EMoney m1 c s) (EMoney m2 c s))
           S (EMoney (m1 + m2) c s)
| E_Sub : forall S m1 m2 c s,
    (m2 <=? m1) = true ->
    step S (EBinary Sub (EMoney m1 c s) (EMoney m2 c s))
           S (EMoney (m1 - m2) c s)
| E_Mul : forall S m1 m2 c s,
    step S (EBinary Mul (EMoney m1 c s) (EMoney m2 c s))
           S (EMoney (m1 * m2) c s)
| E_Div : forall S m1 m2 c s,
    (1 <=? m2) = true ->
    step S (EBinary Div (EMoney m1 c s) (EMoney m2 c s))
           S (EMoney (Nat.div m1 m2) c s)
| E_Lt_True : forall S m1 m2 c s,
    (m1 <? m2) = true ->
    step S (EBinary Lt (EMoney m1 c s) (EMoney m2 c s)) S (EBool true)
| E_Lt_False : forall S m1 m2 c s,
    (m1 <? m2) = false ->
    step S (EBinary Lt (EMoney m1 c s) (EMoney m2 c s)) S (EBool false)
| E_Gt_True : forall S m1 m2 c s,
    (m2 <? m1) = true ->
    step S (EBinary Gt (EMoney m1 c s) (EMoney m2 c s)) S (EBool true)
| E_Gt_False : forall S m1 m2 c s,
    (m2 <? m1) = false ->
    step S (EBinary Gt (EMoney m1 c s) (EMoney m2 c s)) S (EBool false)
| E_Le_True : forall S m1 m2 c s,
    (m1 <=? m2) = true ->
    step S (EBinary Le (EMoney m1 c s) (EMoney m2 c s)) S (EBool true)
| E_Le_False : forall S m1 m2 c s,
    (m1 <=? m2) = false ->
    step S (EBinary Le (EMoney m1 c s) (EMoney m2 c s)) S (EBool false)
| E_Ge_True : forall S m1 m2 c s,
    (m2 <=? m1) = true ->
    step S (EBinary Ge (EMoney m1 c s) (EMoney m2 c s)) S (EBool true)
| E_Ge_False : forall S m1 m2 c s,
    (m2 <=? m1) = false ->
    step S (EBinary Ge (EMoney m1 c s) (EMoney m2 c s)) S (EBool false)
| E_Eq_True : forall S m1 m2 c s,
    (m1 =? m2) = true ->
    step S (EBinary Eq (EMoney m1 c s) (EMoney m2 c s)) S (EBool true)
| E_Eq_False : forall S m1 m2 c s,
    (m1 =? m2) = false ->
    step S (EBinary Eq (EMoney m1 c s) (EMoney m2 c s)) S (EBool false)
| E_If_True : forall S e1 e2,
    step S (EIf (EBool true) e1 e2) S e1
| E_If_False : forall S e1 e2,
    step S (EIf (EBool false) e1 e2) S e2
| E_Let : forall S x v body,
    step S (ELet x v body) S (subst_expr x v body)
| E_Call : forall S params body args,
    length params = length args ->
    step S (ECall (EFunction params body) args)
           S (subst_many params args body)
| E_Mint : forall S a minor c s,
    step S (EMint a (EMoney minor c s))
           (set_balance S a (get_balance S a + minor))
           (EBool true)
| E_Transfer : forall S from to minor c s,
    (minor <=? get_balance S from) = true ->
    step S (ETransfer from to (EMoney minor c s))
           (set_balance (set_balance S from (get_balance S from - minor))
                        to (get_balance S to + minor))
           (EBool true).

Inductive step_star : FinancialState -> Expr -> FinancialState -> Expr -> Prop :=
| star_refl : forall S e, step_star S e S e
| star_step : forall S1 e1 S2 e2 S3 e3,
    step S1 e1 S2 e2 ->
    step_star S2 e2 S3 e3 ->
    step_star S1 e1 S3 e3.
