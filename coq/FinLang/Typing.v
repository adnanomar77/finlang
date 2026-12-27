(** FinLang Typing - nat variables. *)
From Stdlib Require Import Arith Bool String List Lia.
Import ListNotations.
Require Import Syntax.

Inductive AmountKind :=
| AKPlain
| AKFromVerified (p : PolicyId) (s : SourceId).

Inductive Ty :=
| TMoney (c : Currency) (scale : nat)
| TAmount (c : Currency) (k : AmountKind)
| TLinearAsset (ak : AssetKind)
| TAccount
| TOracle (c : Currency) (s : SourceId)
| TVerified (c : Currency) (p : PolicyId) (s : SourceId)
| TUnit
| TBool
| TFunction (params : list Ty) (result : Ty)
| TLoan (id : string)
| TDebt (id : string) (c : Currency)
| TCollateral (id : string) (c : Currency).

Record TypeEnv := mkEnv {
  vars : list (nat * Ty);
  linear : list (nat * Ty);
  policies : list (string * Ty)
}.

Definition env_empty : TypeEnv :=
  mkEnv (@nil (nat * Ty)) (@nil (nat * Ty)) (@nil (string * Ty)).

Fixpoint lookup_nat (x : nat) (l : list (nat * Ty)) : option Ty :=
  match l with
  | [] => None
  | (y, t) :: rest =>
      match Nat.eqb x y with
      | true => Some t
      | false => lookup_nat x rest
      end
  end.

Inductive has_type : TypeEnv -> Expr -> Ty -> Prop :=
| T_Unit : forall env,
    has_type env EUnit TUnit
| T_Int : forall env n,
    has_type env (EInt n) (TAmount USD AKPlain)
| T_Money : forall env m c s,
    has_type env (EMoney m c s) (TMoney c s)
| T_Bool : forall env b,
    has_type env (EBool b) TBool
| T_Add : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Add l r) (TMoney c s)
| T_Sub : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Sub l r) (TMoney c s)
| T_Mul : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Mul l r) (TMoney c s)
| T_Div : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Div l r) (TMoney c s)
| T_Cmp_Lt : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Lt l r) TBool
| T_Cmp_Gt : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Gt l r) TBool
| T_Cmp_Le : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Le l r) TBool
| T_Cmp_Ge : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Ge l r) TBool
| T_Cmp_Eq : forall env l r c s,
    has_type env l (TMoney c s) ->
    has_type env r (TMoney c s) ->
    has_type env (EBinary Eq l r) TBool
| T_If : forall env cnd e1 e2 t,
    has_type env cnd TBool ->
    has_type env e1 t ->
    has_type env e2 t ->
    has_type env (EIf cnd e1 e2) t
| T_Let : forall env x v b t1 t2,
    lookup_nat x (vars env) = None ->
    has_type env v t1 ->
    has_type (mkEnv ((x, t1) :: vars env) (linear env) (policies env)) b t2 ->
    has_type env (ELet x v b) t2
| T_Var_Vars : forall env x t,
    lookup_nat x (vars env) = Some t ->
    has_type env (EVar x) t
| T_Var_Linear : forall env x c,
    lookup_nat x (linear env) = Some (TLinearAsset (Money c)) ->
    has_type env (EVar x) (TLinearAsset (Money c))
| T_Transfer : forall env from to x c,
    lookup_nat x (linear env) = Some (TLinearAsset (Money c)) ->
    has_type env (ETransfer from to (EVar x)) TUnit
| T_Mint : forall env a amt c k,
    has_type env amt (TAmount c k) ->
    has_type env (EMint a amt) TUnit
| T_OracleRead : forall env f,
    has_type env (EOracleRead f) (TOracle USD f)
| T_Validate : forall env o p c f,
    has_type env o (TOracle c f) ->
    has_type env (EValidate o p) (TVerified c p f)
| T_ToAmount : forall env v c p f,
    has_type env v (TVerified c p f) ->
    has_type env (EToAmount v) (TAmount c (AKFromVerified p f))
| T_Function : forall env body s,
    has_type env body s ->
    has_type env (EFunction (@nil nat) body) (TFunction (@nil Ty) s)
| T_Call : forall env f s,
    has_type env f (TFunction (@nil Ty) s) ->
    has_type env (ECall f (@nil Expr)) s
| T_CreateLoan : forall env b p id amt ca cv r,
    has_type env amt (TAmount USD AKPlain) ->
    has_type env cv (TAmount USD AKPlain) ->
    has_type env (ECreateLoan b p id amt ca cv r) (TLoan id)
| T_Repay : forall env b p l pay id,
    has_type env l (TLoan id) ->
    has_type env pay (TAmount USD AKPlain) ->
    has_type env (ERepay b p l pay) TUnit
| T_PriceUpdate : forall env l np id,
    has_type env l (TLoan id) ->
    has_type env np (TAmount USD AKPlain) ->
    has_type env (EPriceUpdate l np) TUnit
| T_Liquidate : forall env l id,
    has_type env l (TLoan id) ->
    has_type env (ELiquidate l) TUnit
| T_Loan : forall env id,
    has_type env (ELoan id) (TLoan id)
| T_PolicyDef : forall env name param pred body s,
    has_type env pred TBool ->
    has_type env body s ->
    has_type env (EPolicyDef name param pred body) s.

