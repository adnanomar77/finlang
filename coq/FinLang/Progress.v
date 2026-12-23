(** FinLang Progress - M5.
    For the pure fragment (arithmetic, comparisons, If, Let, Call,
    Mint): well-typed expressions are either values or can step. *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax Typing Semantics.

Inductive pure_expr : Expr -> Prop :=
  | PE_int : forall n, pure_expr (EInt n)
  | PE_money : forall m c s, pure_expr (EMoney m c s)
  | PE_bool : forall b, pure_expr (EBool b)
  | PE_function : forall ps b, pure_expr (EFunction ps b)
  | PE_add : forall m1 m2 c s,
      pure_expr (EBinary Add (EMoney m1 c s) (EMoney m2 c s))
  | PE_sub : forall m1 m2 c s, m2 <= m1 ->
      pure_expr (EBinary Sub (EMoney m1 c s) (EMoney m2 c s))
  | PE_mul : forall m1 m2 c s,
      pure_expr (EBinary Mul (EMoney m1 c s) (EMoney m2 c s))
  | PE_div : forall m1 m2 c s, 1 <= m2 ->
      pure_expr (EBinary Div (EMoney m1 c s) (EMoney m2 c s))
  | PE_lt : forall m1 m2 c s,
      pure_expr (EBinary Lt (EMoney m1 c s) (EMoney m2 c s))
  | PE_gt : forall m1 m2 c s,
      pure_expr (EBinary Gt (EMoney m1 c s) (EMoney m2 c s))
  | PE_le : forall m1 m2 c s,
      pure_expr (EBinary Le (EMoney m1 c s) (EMoney m2 c s))
  | PE_ge : forall m1 m2 c s,
      pure_expr (EBinary Ge (EMoney m1 c s) (EMoney m2 c s))
  | PE_eq : forall m1 m2 c s,
      pure_expr (EBinary Eq (EMoney m1 c s) (EMoney m2 c s))
  | PE_if : forall b e1 e2, pure_expr (EIf (EBool b) e1 e2)
  | PE_let : forall x v b, pure_expr (ELet x v b)
  | PE_call : forall b, pure_expr (ECall (EFunction [] b) [])
  | PE_mint : forall a m c s, pure_expr (EMint a (EMoney m c s)).

Definition empty_state : FinancialState :=
  mkState (@nil (string * nat)) (@nil (string * string))
          (@nil (string * nat)) (@nil (string * nat))
          (@nil (string * nat)) (@nil (string * LoanStatus))
          (@nil (string * nat)) (@nil (string * nat)).

Theorem progress_pure : forall e τ,
    has_type env_empty e τ ->
    pure_expr e ->
    value e \/ exists S S' e', step S e S' e'.
Proof.
  intros e τ HT HP. destruct HP.
  - left. constructor.
  - left. constructor.
  - left. constructor.
  - left. constructor.
  - right. exists empty_state. exists empty_state. exists (EMoney (m1 + m2) c s). apply E_Add.
  - right. exists empty_state. exists empty_state. exists (EMoney (m1 - m2) c s).
    apply E_Sub. apply Nat.leb_le. assumption.
  - right. exists empty_state. exists empty_state. exists (EMoney (m1 * m2) c s). apply E_Mul.
  - right. exists empty_state. exists empty_state. exists (EMoney (Nat.div m1 m2) c s).
    apply E_Div. apply Nat.leb_le. assumption.
  - right. exists empty_state. exists empty_state.
    destruct (Nat.ltb m1 m2) eqn:E.
    + exists (EBool true). apply E_Lt_True. exact E.
    + exists (EBool false). apply E_Lt_False. exact E.
  - right. exists empty_state. exists empty_state.
    destruct (Nat.ltb m2 m1) eqn:E.
    + exists (EBool true). apply E_Gt_True. exact E.
    + exists (EBool false). apply E_Gt_False. exact E.
  - right. exists empty_state. exists empty_state.
    destruct (Nat.leb m1 m2) eqn:E.
    + exists (EBool true). apply E_Le_True. exact E.
    + exists (EBool false). apply E_Le_False. exact E.
  - right. exists empty_state. exists empty_state.
    destruct (Nat.leb m2 m1) eqn:E.
    + exists (EBool true). apply E_Ge_True. exact E.
    + exists (EBool false). apply E_Ge_False. exact E.
  - right. exists empty_state. exists empty_state.
    destruct (Nat.eqb m1 m2) eqn:E.
    + exists (EBool true). apply E_Eq_True. exact E.
    + exists (EBool false). apply E_Eq_False. exact E.
  - right. exists empty_state. exists empty_state.
    destruct b.
    + exists e1. apply E_If_True.
    + exists e2. apply E_If_False.
  - right. exists empty_state. exists empty_state. exists (subst_expr x v b). apply E_Let.
  - right. exists empty_state. exists empty_state. exists b.
    apply E_Call. reflexivity.
  - right. exists empty_state.
    exists (set_balance empty_state a (get_balance empty_state a + m)).
    exists (EBool true). apply E_Mint.
Qed.
