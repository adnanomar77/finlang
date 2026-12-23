(** FinLang Semantics - Small-step relation (M3). *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax.

(* Generic assoc-list lookup *)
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

(* Value judgement - used by Progress theorem (M5) *)
Inductive value : Expr -> Prop :=
| V_Int : forall n, value (EInt n)
| V_Money : forall m c s, value (EMoney m c s)
| V_Bool : forall b, value (EBool b)
| V_Function : forall params body, value (EFunction params body).

(* Small-step relation *)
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
    step S (EBinary Lt (EMoney m1 c s) (EMoney m2 c s))
           S (EBool true)
| E_Lt_False : forall S m1 m2 c s,
    (m1 <? m2) = false ->
    step S (EBinary Lt (EMoney m1 c s) (EMoney m2 c s))
           S (EBool false)
| E_If_True : forall S e1 e2,
    step S (EIf (EBool true) e1 e2) S e1
| E_If_False : forall S e1 e2,
    step S (EIf (EBool false) e1 e2) S e2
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

(* Reflexive-transitive closure *)
Inductive step_star : FinancialState -> Expr -> FinancialState -> Expr -> Prop :=
| star_refl : forall S e, step_star S e S e
| star_step : forall S1 e1 S2 e2 S3 e3,
    step S1 e1 S2 e2 ->
    step_star S2 e2 S3 e3 ->
    step_star S1 e1 S3 e3.
