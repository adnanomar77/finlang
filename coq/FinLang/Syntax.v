(** FinLang Syntax - nat variables for alpha-conversion support. *)
From Stdlib Require Import Arith Bool String List Lia.
Import ListNotations.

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
| ELet (name : nat) (value body : Expr)
| EVar (name : nat)
| ECreateLoan (borrower pool loan_id : string) (amt : Expr)
              (coll_asset : string) (coll_val : Expr) (ratio : nat)
| ERepay (borrower pool : string) (loan payment : Expr)
| EPriceUpdate (loan : Expr) (new_price : Expr)
| ELiquidate (loan : Expr)
| ELoan (loan_id : string)
| ECall (f : Expr) (args : list Expr)
| EFunction (params : list nat) (body : Expr)
| EPolicyDef (name : string) (param : nat) (pred body : Expr).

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

Fixpoint srem (x : nat) (l : list nat) : list nat :=
  match l with
  | [] => []
  | y :: ys => if Nat.eqb x y then srem x ys else y :: srem x ys
  end.

Fixpoint srem_many (xs : list nat) (l : list nat) : list nat :=
  match xs with
  | [] => l
  | x :: rest => srem_many rest (srem x l)
  end.

Fixpoint fv (e : Expr) : list nat :=
  match e with
  | EUnit => []
  | EInt _ => []
  | EMoney _ _ _ => []
  | EBool _ => []
  | EVar x => [x]
  | EBinary _ l r => fv l ++ fv r
  | EIf c t f => fv c ++ fv t ++ fv f
  | ETransfer _ _ a => fv a
  | EMint _ a => fv a
  | EOracleRead _ => []
  | EValidate o _ => fv o
  | EToAmount v => fv v
  | ELet x v b => srem x (fv v ++ fv b)
  | ECreateLoan _ _ _ amt _ cv _ => fv amt ++ fv cv
  | ERepay _ _ l p => fv l ++ fv p
  | EPriceUpdate l np => fv l ++ fv np
  | ELiquidate l => fv l
  | ELoan _ => []
  | EFunction ps b => srem_many ps (fv b)
  | ECall f args => fv f ++ flat_map fv args
  | EPolicyDef _ param pred body => srem param (fv pred ++ fv body)
  end.

Definition fresh (l : list nat) : nat := S (fold_right Nat.max 0 l).

Lemma nat_in_le_max : forall l x, In x l -> x <= fold_right Nat.max 0 l.
Proof.
  intros l x Hin. induction l as [| h t IH].
  - destruct Hin.
  - simpl. destruct Hin as [Heq | Hin'].
    + subst. apply Nat.le_max_l.
    + eapply Nat.le_trans; [apply IH; exact Hin' | apply Nat.le_max_r].
Qed.

Lemma fresh_not_in : forall l, ~ In (fresh l) l.
Proof.
  intros l Hin. pose proof (nat_in_le_max l (fresh l) Hin) as Hle.
  unfold fresh in Hle. lia.
Qed.



