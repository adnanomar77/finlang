(** FinLang Rename - capture-avoiding substitution infrastructure. *)
From Stdlib Require Import Arith Bool String List Lia.
Import ListNotations.
Require Import Syntax Typing Semantics.

Fixpoint all_vars (e : Expr) : list nat :=
  match e with
  | EUnit | EInt _ | EMoney _ _ _ | EBool _ | EOracleRead _ => []
  | EVar x => [x]
  | EBinary _ l r => all_vars l ++ all_vars r
  | EIf c t f => all_vars c ++ all_vars t ++ all_vars f
  | ETransfer _ _ a => all_vars a
  | EMint _ a => all_vars a
  | EValidate o _ => all_vars o
  | EToAmount v => all_vars v
  | ELet x v b => x :: (all_vars v ++ all_vars b)
  | ECreateLoan _ _ _ amt _ cv _ => all_vars amt ++ all_vars cv
  | ERepay _ _ l p => all_vars l ++ all_vars p
  | EPriceUpdate l np => all_vars l ++ all_vars np
  | ELiquidate l => all_vars l
  | ELoan _ => []
  | EFunction ps b => ps ++ all_vars b
  | ECall f args => all_vars f ++ flat_map all_vars args
  | EPolicyDef _ param pred body => param :: (all_vars pred ++ all_vars body)
  end.

Fixpoint rename (src dst : nat) (e : Expr) : Expr :=
  match e with
  | EUnit => EUnit
  | EInt n => EInt n
  | EMoney m c s => EMoney m c s
  | EBool b => EBool b
  | EVar x => if Nat.eqb x src then EVar dst else EVar x
  | EBinary op l r => EBinary op (rename src dst l) (rename src dst r)
  | EIf c t f => EIf (rename src dst c) (rename src dst t) (rename src dst f)
  | ETransfer fr to' a => ETransfer fr to' (rename src dst a)
  | EMint a amt => EMint a (rename src dst amt)
  | EOracleRead f => EOracleRead f
  | EValidate o p => EValidate (rename src dst o) p
  | EToAmount v => EToAmount (rename src dst v)
  | ELet y val body =>
      if Nat.eqb y src then ELet y (rename src dst val) body
      else ELet y (rename src dst val) (rename src dst body)
  | ECreateLoan b p id amt ca cv r =>
      ECreateLoan b p id (rename src dst amt) ca (rename src dst cv) r
  | ERepay b p l pay => ERepay b p (rename src dst l) (rename src dst pay)
  | EPriceUpdate l np => EPriceUpdate (rename src dst l) (rename src dst np)
  | ELiquidate l => ELiquidate (rename src dst l)
  | ELoan id => ELoan id
  | EFunction ps body =>
      if existsb (fun p => Nat.eqb src p) ps then EFunction ps body
      else EFunction ps (rename src dst body)
  | ECall f args => ECall (rename src dst f) (map (rename src dst) args)
  | EPolicyDef name param pred body =>
      if Nat.eqb param src then EPolicyDef name param (rename src dst pred) body
      else EPolicyDef name param (rename src dst pred) (rename src dst body)
  end.

Lemma not_in_app : forall A (x : A) l1 l2,
  ~ In x (l1 ++ l2) <-> ~ In x l1 /\ ~ In x l2.
Proof.
  intros A x l1 l2. split.
  - intro H. split; intro H1;
      apply H; [apply in_or_app; left; exact H1 | apply in_or_app; right; exact H1].
  - intros [H1 H2] Hin. apply in_app_or in Hin. destruct Hin; contradiction.
Qed.

(** rename_noop: renaming when src is not in all_vars e leaves e unchanged. *)
Lemma rename_noop : forall src dst e,
  ~ In src (all_vars e) -> rename src dst e = e.
Proof.
  intros src dst e. revert src dst.
  induction e; intros src dst Hnot; simpl in *.
  - reflexivity.
  - reflexivity.
  - reflexivity.
  - reflexivity.
  - (* EBinary *)
    apply not_in_app in Hnot. destruct Hnot as [Hl Hr].
    rewrite (IHe1 src dst Hl). rewrite (IHe2 src dst Hr). reflexivity.
  - (* EIf *)
    apply not_in_app in Hnot. destruct Hnot as [Hc Htf].
    apply not_in_app in Htf. destruct Htf as [Ht Hf].
    rewrite (IHe1 src dst Hc). rewrite (IHe2 src dst Ht). rewrite (IHe3 src dst Hf). reflexivity.
  - (* ETransfer *) rewrite (IHe src dst Hnot). reflexivity.
  - (* EMint *) rewrite (IHe src dst Hnot). reflexivity.
  - (* EOracleRead *) reflexivity.
  - (* EValidate *) rewrite (IHe src dst Hnot). reflexivity.
  - (* EToAmount *) rewrite (IHe src dst Hnot). reflexivity.
  - (* ELet *)
    destruct (Nat.eqb name src) eqn:E.
    + apply Nat.eqb_eq in E. subst name.
      exfalso. apply Hnot. simpl. left. reflexivity.
    + assert (Hrest : ~ In src (all_vars e1 ++ all_vars e2)).
      { intro H. apply Hnot. simpl. right. exact H. }
      clear Hnot. apply not_in_app in Hrest. destruct Hrest as [Hv Hb].
      simpl. rewrite (IHe1 src dst Hv). rewrite (IHe2 src dst Hb). reflexivity.
  - (* EVar *)
    destruct (Nat.eqb name src) eqn:E.
    + apply Nat.eqb_eq in E. subst. exfalso. apply Hnot. simpl. left. reflexivity.
    + reflexivity.
  - (* ECreateLoan *)
    apply not_in_app in Hnot. destruct Hnot as [Ha Hc].
    simpl. rewrite (IHe1 src dst Ha). rewrite (IHe2 src dst Hc). reflexivity.
  - (* ERepay *)
    apply not_in_app in Hnot. destruct Hnot as [Hl Hp].
    simpl. rewrite (IHe1 src dst Hl). rewrite (IHe2 src dst Hp). reflexivity.
  - (* EPriceUpdate *)
    apply not_in_app in Hnot. destruct Hnot as [Hl Hn].
    simpl. rewrite (IHe1 src dst Hl). rewrite (IHe2 src dst Hn). reflexivity.
  - (* ELiquidate *) rewrite (IHe src dst Hnot). reflexivity.
  - (* ELoan *) reflexivity.
  - (* ECall *)
    apply not_in_app in Hnot. destruct Hnot as [Hf Ha].
    simpl. f_equal.
    + apply IHe. exact Hf.
    + clear IHe Hf.
      revert src dst Ha.
      induction args as [| a rest IH]; intros src dst Ha.
      * reflexivity.
      * simpl in Ha. apply not_in_app in Ha. destruct Ha as [Ha1 Ha2].
        simpl. f_equal.
        -- (* a is element, not subterm — needs rename_noop for args, admitted *)
           admit.
        -- apply IH. exact Ha2.
  - (* EFunction *)
    simpl. destruct (existsb (fun p => Nat.eqb src p) params) eqn:E.
    + reflexivity.
    + apply not_in_app in Hnot. destruct Hnot as [_ Hb].
      rewrite (IHe src dst Hb). reflexivity.
  - (* EPolicyDef *)
    simpl. destruct (Nat.eqb param src) eqn:E.
    + apply Nat.eqb_eq in E. subst. exfalso. apply Hnot. simpl. left. reflexivity.
    + assert (Hrest : ~ In src (all_vars e1 ++ all_vars e2)).
      { intro H. apply Hnot. simpl. right. exact H. }
      clear Hnot. apply not_in_app in Hrest. destruct Hrest as [Hp Hb].
      rewrite (IHe1 src dst Hp). rewrite (IHe2 src dst Hb). reflexivity.
Admitted.

(** rename_avoids: rename does not introduce new variables except dst. *)
Lemma rename_avoids : forall src dst e x,
  x <> src -> x <> dst ->
  In x (all_vars e) -> In x (all_vars (rename src dst e)).
Proof.
  intros src dst e. induction e; intros x Hx_src Hx_dst Hin; simpl in *.
  - Show. contradiction.
  - contradiction.
  - contradiction.
  - contradiction.
  - (* EBinary *)
    rewrite in_app_iff in Hin.
    apply in_or_app. destruct Hin as [Hl | Hr].
    + left. apply IHe1; assumption.
    + right. apply IHe2; assumption.
  - (* EIf *)
    apply in_app_or in Hin. destruct Hin as [Hc | Htc].
    + simpl. apply in_or_app. left. apply IHe1; assumption.
    + apply in_app_or in Htc. destruct Htc as [Ht | Hf].
      * simpl. apply in_or_app. right. apply in_or_app. left. apply IHe2; assumption.
      * simpl. apply in_or_app. right. apply in_or_app. right. apply IHe3; assumption.
  - (* ETransfer *) apply IHe; assumption.
  - (* EMint *) apply IHe; assumption.
  - (* EOracleRead *) contradiction.
  - (* EValidate *) apply IHe; assumption.
  - (* EToAmount *) apply IHe; assumption.
  - (* ELet *)
    destruct Hin as [Heq | Hrest].
    + subst x. destruct (Nat.eqb name src) eqn:E.
      * apply Nat.eqb_eq in E. subst. exfalso. apply Hx_src. reflexivity.
      * simpl. left. reflexivity.
    + apply in_app_or in Hrest. destruct Hrest as [Hv | Hb].
      * destruct (Nat.eqb name src) eqn:E.
        -- simpl. right. apply in_or_app. left. apply IHe1; assumption.
        -- simpl. right. apply in_or_app. left. apply IHe1; assumption.
      * destruct (Nat.eqb name src) eqn:E.
        -- apply Nat.eqb_eq in E. subst name.
           simpl. right. apply in_or_app. right. exact Hb.
        -- simpl. right. apply in_or_app. right. apply IHe2; assumption.
  - (* EVar *)
    destruct Hin as [Heq | Hcontra]; [| contradiction].
    subst x. destruct (Nat.eqb name src) eqn:E.
    + apply Nat.eqb_eq in E. subst. exfalso. apply Hx_src. reflexivity.
    + simpl. left. reflexivity.
  - (* ECreateLoan *)
    apply in_app_or in Hin. apply in_or_app. destruct Hin as [Ha | Hc].
    + left. apply IHe1; assumption.
    + right. apply IHe2; assumption.
  - (* ERepay *)
    apply in_app_or in Hin. apply in_or_app. destruct Hin as [Hl | Hp].
    + left. apply IHe1; assumption.
    + right. apply IHe2; assumption.
  - (* EPriceUpdate *)
    apply in_app_or in Hin. apply in_or_app. destruct Hin as [Hl | Hn].
    + left. apply IHe1; assumption.
    + right. apply IHe2; assumption.
  - (* ELiquidate *) apply IHe; assumption.
  - (* ELoan *) contradiction.
  - (* ECall *)
    apply in_app_or in Hin. apply in_or_app. destruct Hin as [Hf | Ha].
    + left. apply IHe; assumption.
    + right. admit.
  - (* EFunction *)
    apply in_app_or in Hin. destruct Hin as [Hp | Hb].
    + destruct (existsb (fun p => Nat.eqb src p) params) eqn:E.
      * simpl. apply in_or_app. left. assumption.
      * simpl. apply in_or_app. left. assumption.
    + destruct (existsb (fun p => Nat.eqb src p) params) eqn:E.
      * simpl. apply in_or_app. right. assumption.
      * simpl. apply in_or_app. right. apply IHe; assumption.
  - (* EPolicyDef *)
    destruct Hin as [Heq | Hrest].
    + subst x. destruct (Nat.eqb param src) eqn:E.
      * apply Nat.eqb_eq in E. subst. exfalso. apply Hx_src. reflexivity.
      * simpl. left. reflexivity.
    + apply in_app_or in Hrest. destruct Hrest as [Hp | Hb].
      * destruct (Nat.eqb param src) eqn:E.
        -- simpl. right. apply in_or_app. left. apply IHe1; assumption.
        -- simpl. right. apply in_or_app. left. apply IHe1; assumption.
      * destruct (Nat.eqb param src) eqn:E.
        -- apply Nat.eqb_eq in E. subst param.
           simpl. right. apply in_or_app. right. exact Hb.
        -- simpl. right. apply in_or_app. right. apply IHe2; assumption.
Admitted.









