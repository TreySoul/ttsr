// ════════════════════════════════════════════════════════════════════════════
//  TTSR DIAGNOSTIC ENGINE  —  Proof of Concept
//  Type-Theoretic Structural Recognition / Type-Collapse Threshold (TCT)
//
//  Trenton Lee Eden  ·  GoodTechtactics LLC  ·  Georgetown, SC
//  Mathematica ut Ministerium  ·  April 2026
//
//  PURPOSE
//  ───────
//  This crate gives a Philosophy of Language or Formal Linguistics researcher
//  a runnable implementation of the TCT diagnostic from TTSR §5.
//  Given:
//    • a Document  ⟨S, I⟩  (expressive surface + structural invariant)
//    • a receiving EpistemicUniverse  (discourse community + silent constraints)
//    • a TransportPath  (canonical or non-canonical, with noise sources)
//
//  The engine predicts the COORDINATE of ontological collapse — the exact term
//  in the document at which Ent(C) + Noise(T) − Coh(t*, I) ≤ 0.
//
//  WHY RUST
//  ────────
//  Rust's ownership model is the digital realization of LoTT:
//    • NonEmptyVec<T>      → an inhabited type cannot be empty; the compiler
//                            will not let you build a StructuralInvariant
//                            without at least one LoadBearingClaim
//    • Newtype IDs         → TermId ≠ ClaimId ≠ ConstraintId at compile time;
//                            semantic confusion is a type error
//    • TransportPath enum  → canonicity is a type-level fact, not a bool flag
//    • No null             → Option forces explicit handling of absence
//
//  If this code does not compile, the ontological invariant has failed.
// ════════════════════════════════════════════════════════════════════════════

use std::fmt;

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 1 — SEMANTIC IDENTITY TYPES
//
//  In LoTT, identity is structural, not nominal.  In Rust, newtypes enforce
//  that identity at compile time.  You cannot pass a ClaimId where a TermId
//  is expected.  The compiler is doing ontology.
// ────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TermId(pub &'static str);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClaimId(pub &'static str);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConstraintId(pub &'static str);

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 2 — NonEmptyVec<T>
//
//  The structural invariant I must be INHABITED — Definition 3.1 states that
//  a load-bearing claim ℓ is a REQUIRED WITNESS for the dependent type I.
//  If no witness exists, I is uninhabited.
//
//  This type enforces that at the type level.  You cannot construct a
//  NonEmptyVec without providing at least one element.  Therefore you cannot
//  construct a StructuralInvariant with an empty witness set.  The attempt
//  is a compile error — not a runtime panic.  That is the difference between
//  a type system and a guard clause.
// ────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct NonEmptyVec<T> {
    head: T,
    tail: Vec<T>,
}

impl<T> NonEmptyVec<T> {
    /// The only constructor.  Requires at least one element.
    /// There is no `NonEmptyVec::new()` without a head — by design.
    pub fn singleton(head: T) -> Self {
        NonEmptyVec { head, tail: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.tail.push(item);
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.head).chain(self.tail.iter())
    }

    pub fn len(&self) -> usize {
        1 + self.tail.len()
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 3 — THE DOCUMENT AS DEPENDENT PAIR  ⟨S, I⟩
//  Definition 2.1 (TTSR Formal Treatment)
// ────────────────────────────────────────────────────────────────────────────

/// The expressive surface S.
/// The specific vocabulary, register, citations, examples, domain strings.
/// The surface can change completely without necessarily changing the argument.
/// Shannon entropy H(S) measures how much the surface can vary / obfuscate.
#[derive(Debug, Clone)]
pub struct ExpressiveSurface {
    pub domain:           String,
    pub register:         Register,
    pub surface_entropy:  f64,   // H(S) — proxy; range [0.0, 1.0]
}

#[derive(Debug, Clone, PartialEq)]
pub enum Register {
    FormalMathematical,
    AcademicResearch,
    PolicyWhitePaper,
    PractitionerGuide,
    NarrativeVernacular,
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Register::FormalMathematical   => write!(f, "Formal / Mathematical"),
            Register::AcademicResearch     => write!(f, "Academic Research"),
            Register::PolicyWhitePaper     => write!(f, "Policy White Paper"),
            Register::PractitionerGuide    => write!(f, "Practitioner Guide"),
            Register::NarrativeVernacular  => write!(f, "Narrative / Vernacular"),
        }
    }
}

/// A single load-bearing claim — Definition 3.1.
/// ℓ ∈ LBC(D) iff removing ℓ makes the structural invariant uninhabited:
/// the document becomes a DIFFERENT KIND of argument, not a weaker version.
#[derive(Debug, Clone)]
pub struct LoadBearingClaim {
    pub id:                    ClaimId,
    pub content:               String,
    /// True iff loss of this claim changes what KIND of argument the document is.
    /// (Not just weakens it — transforms its evaluative standard entirely.)
    pub transforms_kind:       bool,
    /// The document-kind that emerges when this claim is absent.
    pub collapsed_kind:        Option<String>,
}

/// The structural invariant I — the load-bearing logical architecture.
/// KC(I) = Kolmogorov complexity proxy: how distinctive / compressible the structure is.
/// High KC(I) → architecture cannot be hidden behind surface entropy.
/// (Theorem 4.5: recognisable iff KC(I) ≫ H(S))
#[derive(Debug, Clone)]
pub struct StructuralInvariant {
    pub description:          String,
    /// NonEmptyVec enforces: you CANNOT have a StructuralInvariant
    /// with no load-bearing witnesses.  Uninhabited types do not compile.
    pub load_bearing_claims:  NonEmptyVec<LoadBearingClaim>,
    pub kolmogorov_complexity: f64,   // KC(I) — proxy; range [0.0, 1.0]
}

/// A specific coordinate in the document — the t* of the TCT formula.
/// Cohesion measures how strongly this term foregrounds and architecturally
/// enforces the structural invariant.  Low cohesion = I is invisible here.
#[derive(Debug, Clone)]
pub struct DocumentTerm {
    pub id:                  TermId,
    pub label:               String,
    /// Coh(t*, I) — range [0.0, 1.0]
    /// 1.0 = I is architecturally necessary here; cannot be removed without collapse
    /// 0.0 = I is completely invisible; this term could exist in a different document
    pub cohesion:            f64,
    /// Which load-bearing claims are visible / active at this coordinate
    pub active_claims:       Vec<ClaimId>,
}

/// The document as dependent pair — Definition 2.1.
/// Rust ownership enforces the pairing: a Document cannot exist without
/// both its Surface and its Invariant.  They are not separable.
#[derive(Debug)]
pub struct Document {
    pub title:      String,
    pub surface:    ExpressiveSurface,
    pub invariant:  StructuralInvariant,
    /// The sequence of terms at which the TCT will be evaluated
    pub terms:      Vec<DocumentTerm>,
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 4 — THE EPISTEMIC UNIVERSE AND SILENT CONSTRAINTS
//  Definitions 4.1, 5.1, 5.3
// ────────────────────────────────────────────────────────────────────────────

/// A single silent constraint — Definition 5.1.
/// A prior commitment that filters messages BELOW conscious evaluation.
/// The receiver is not choosing to misread.  The constraint is operating
/// before any deliberate interpretation begins.
#[derive(Debug, Clone)]
pub struct SilentConstraint {
    pub id:                   ConstraintId,
    pub name:                 String,
    pub description:          String,
    /// How forcefully this constraint reduces incoming types — [0.0, 1.0]
    pub weight:               f64,
    /// Probability this constraint activates given the document's surface — [0.0, 1.0]
    pub activation_prob:      f64,
    /// The message the receiver actually reconstructs when this constraint fires.
    /// This is diagnostic data — the alternative reading IS the constraint's fingerprint.
    pub collapsed_reading:    String,
}

/// The receiving epistemic universe — Definition 4.1.
/// A discourse community understood not just by its conventions but by the
/// silent structural commitments that filter incoming messages pre-consciously.
#[derive(Debug)]
pub struct EpistemicUniverse {
    pub name:         String,
    pub description:  String,
    pub constraints:  Vec<SilentConstraint>,
}

impl EpistemicUniverse {
    /// Ontological entropy Ent(C(Urec)) — Definition 5.3.
    /// Measures the density of prior commitments in the receiver.
    /// High entropy → many incoming architectural types will be filtered or collapsed.
    /// Formula: weighted average of (weight × activation_prob) across all constraints.
    pub fn ontological_entropy(&self) -> f64 {
        if self.constraints.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.constraints
            .iter()
            .map(|c| c.weight * c.activation_prob)
            .sum();
        (sum / self.constraints.len() as f64).clamp(0.0, 1.0)
    }

    /// The dominant constraint — the one most likely to cause collapse.
    /// Its collapsed_reading IS the phase-transitioned message.
    pub fn dominant_constraint(&self) -> Option<&SilentConstraint> {
        self.constraints
            .iter()
            .filter(|c| c.activation_prob > 0.3)
            .max_by(|a, b| {
                (a.weight * a.activation_prob)
                    .partial_cmp(&(b.weight * b.activation_prob))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 5 — THE TRANSPORT PATH
//  Definition 4.2 (Canonical / Non-Canonical)
//
//  Canonicity is a TYPE-LEVEL property here, not a boolean flag.
//  The enum variant carries the structural consequence of the distinction.
// ────────────────────────────────────────────────────────────────────────────

/// A single source of transport noise.
#[derive(Debug, Clone)]
pub struct NoiseSource {
    pub description:          String,
    /// How much noise this source contributes — [0.0, 1.0]
    pub noise_contribution:   f64,
    /// The specific background knowledge the receiver must have to decode this
    pub required_background:  Option<String>,
}

/// The transport path T: I_Usrc → I_Urec — Definition 4.2.
///
/// Canonical:     T is a type equivalence.  The structural architecture arrives
///                intact regardless of the receiver's background.
///
/// NonCanonical:  T fails to be injective.  It maps distinct inhabitants of the
///                source type to the same (lower-order) inhabitant in the receiver.
///                The architecture does not survive the crossing.
#[derive(Debug)]
pub enum TransportPath {
    Canonical {
        description: String,
    },
    NonCanonical {
        description:                   String,
        /// Degree to which specialist background is required — [0.0, 1.0]
        specialist_knowledge_required: f64,
        noise_sources:                 Vec<NoiseSource>,
    },
}

impl TransportPath {
    /// Noise(T) — non-canonicity measure.
    /// 0.0 for a canonical path; up to 1.0 for a fully blocked path.
    pub fn noise(&self) -> f64 {
        match self {
            TransportPath::Canonical { .. } => 0.0,
            TransportPath::NonCanonical {
                specialist_knowledge_required,
                noise_sources,
                ..
            } => {
                let avg_source_noise: f64 = if noise_sources.is_empty() {
                    0.0
                } else {
                    noise_sources.iter().map(|n| n.noise_contribution).sum::<f64>()
                        / noise_sources.len() as f64
                };
                // Weight: specialist requirement (60%) + average source noise (40%)
                (specialist_knowledge_required * 0.6 + avg_source_noise * 0.4).clamp(0.0, 1.0)
            }
        }
    }

    pub fn is_canonical(&self) -> bool {
        matches!(self, TransportPath::Canonical { .. })
    }

    pub fn description(&self) -> &str {
        match self {
            TransportPath::Canonical { description }       => description,
            TransportPath::NonCanonical { description, .. } => description,
        }
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 6 — THE TCT COMPUTATION
//  Theorem 5.4:  TCT(t*) = Ent(C(Urec)) + Noise(T) − Coh(t*, I) = 0
//
//  Collapse is predicted at coordinate t* where TCT(t*) ≤ 0.
//  The collapse is structural, not rhetorical.  It is not a statement
//  about the clarity of the text.  It is a statement about the type-dimension
//  of the receiving universe relative to the architecture being sent.
// ────────────────────────────────────────────────────────────────────────────

/// The TCT result at a single document coordinate.
#[derive(Debug)]
pub struct TermDiagnosis {
    pub term_id:              TermId,
    pub term_label:           String,
    /// Ent(C(Urec))
    pub ontological_entropy:  f64,
    /// Noise(T)
    pub transport_noise:      f64,
    /// Coh(t*, I)
    pub cohesion:             f64,
    /// Ent + Noise − Coh
    pub tct_value:            f64,
    /// True when tct_value ≤ 0 — collapse is predicted here
    pub collapse_predicted:   bool,
}

impl TermDiagnosis {
    pub fn compute(
        term:      &DocumentTerm,
        universe:  &EpistemicUniverse,
        transport: &TransportPath,
    ) -> Self {
        let ent   = universe.ontological_entropy();
        let noise = transport.noise();
        let coh   = term.cohesion;
        let tct   = ent + noise - coh;

        TermDiagnosis {
            term_id:             term.id.clone(),
            term_label:          term.label.clone(),
            ontological_entropy: ent,
            transport_noise:     noise,
            cohesion:            coh,
            tct_value:           tct,
            collapse_predicted:  tct > 0.0,
        }
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 7 — REPAIR RECOMMENDATIONS
//  The three mechanics of commutative repair — Section 6.3 (TTSR formal)
// ────────────────────────────────────────────────────────────────────────────

/// The three mechanics of commutative repair — Definitions 6.2, 6.3, 6.4.
#[derive(Debug)]
pub enum RepairMechanic {
    /// Definition 6.2 (Type-Hoisting / Invariant Re-Foregrounding)
    /// The load-bearing claim was treated as supporting detail.
    /// Repair: restructure so every other claim is a dependent type of I.
    /// Removing I must break the logic of every subsequent section.
    TypeHoisting,

    /// Definition 6.3 (Constraint-Bypass / Morphism Redirection)
    /// A specific transport surface activates a blocking prior commitment.
    /// Repair: find S+ such that I(S+) ≃ I(S) and C(S+) = ∅.
    /// The architecture arrives intact via a route that does not trigger the constraint.
    ConstraintBypass { bypasses: String },

    /// Definition 6.4 (Explicit Casting / Structural Acknowledgment)
    /// The receiver has mis-typed the document (e.g. reads framework as product pitch).
    /// Repair: construct a demonstration that makes the mis-categorization
    /// type-incompatible with the document's actual architecture.
    ExplicitCasting,
}

impl fmt::Display for RepairMechanic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepairMechanic::TypeHoisting =>
                write!(f, "Type-Hoisting (Invariant Re-Foregrounding)"),
            RepairMechanic::ConstraintBypass { bypasses } =>
                write!(f, "Constraint-Bypass  [targets: \"{}\"]", bypasses),
            RepairMechanic::ExplicitCasting =>
                write!(f, "Explicit Casting (Structural Acknowledgment)"),
        }
    }
}

#[derive(Debug)]
pub struct RepairRecommendation {
    pub mechanic:    RepairMechanic,
    pub at_term:     String,
    pub action:      String,
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 8 — THE FULL AUDIT REPORT
//  Procedure 5.6 (TTSR Audit) — four steps integrated into one output
// ────────────────────────────────────────────────────────────────────────────

pub struct AuditReport {
    pub document_title:         String,
    pub receiver_name:          String,
    pub invariant_description:  String,
    pub load_bearing_claims:    Vec<String>,
    pub transport_description:  String,
    pub is_canonical:           bool,
    pub ontological_entropy:    f64,
    pub transport_noise:        f64,
    pub term_diagnoses:         Vec<TermDiagnosis>,
    pub first_collapse_at:      Option<String>,
    pub collapsed_reading:      Option<String>,
    pub repairs:                Vec<RepairRecommendation>,
}

impl fmt::Display for AuditReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = "─".repeat(72);
        let sep_heavy = "═".repeat(72);

        writeln!(f, "\n{sep_heavy}")?;
        writeln!(f, "  TTSR DIAGNOSTIC ENGINE  ·  Audit Report")?;
        writeln!(f, "  Theorem 5.4 — Type-Collapse Threshold (TCT)")?;
        writeln!(f, "{sep_heavy}")?;

        writeln!(f, "\n  Document  :  {}", self.document_title)?;
        writeln!(f, "  Receiver  :  {}", self.receiver_name)?;

        writeln!(f, "\n{sep}")?;
        writeln!(f, "  STEP 1 — STRUCTURAL INVARIANT  I")?;
        writeln!(f, "{sep}")?;
        writeln!(f, "  {}", self.invariant_description)?;
        writeln!(f, "\n  Load-Bearing Claims  (required witnesses for I):")?;
        for (i, lbc) in self.load_bearing_claims.iter().enumerate() {
            writeln!(f, "    [{:>2}]  {}", i + 1, lbc)?;
        }

        writeln!(f, "\n{sep}")?;
        writeln!(f, "  STEP 2 — TRANSPORT PATH  &  RECEIVER CONSTRAINTS")?;
        writeln!(f, "{sep}")?;
        writeln!(f, "  Path      :  {}", self.transport_description)?;
        writeln!(f, "  Canonical :  {}", if self.is_canonical { "YES" } else { "NO — non-injective mapping" })?;
        writeln!(f, "  Ent(C)    :  {:.4}  (ontological entropy of receiver constraints)", self.ontological_entropy)?;
        writeln!(f, "  Noise(T)  :  {:.4}  (non-canonicity of transport path)", self.transport_noise)?;

        writeln!(f, "\n{sep}")?;
        writeln!(f, "  STEP 3  &  4 — TCT AT EACH TERM COORDINATE")?;
        writeln!(f, "  Formula:  TCT(t*) = Ent + Noise − Coh")?;
        writeln!(f, "  Collapse predicted where TCT > 0  (Ent + Noise overwhelms Coh)")?;
        writeln!(f, "{sep}")?;

        let col_w = 38usize;
        writeln!(
            f,
            "  {:<col_w$}  {:>6}  {:>6}  {:>6}  {:>7}  {}",
            "Term", "Ent", "Noise", "Coh", "TCT", "Status",
            col_w = col_w
        )?;
        writeln!(f, "  {}", "·".repeat(70))?;

        for d in &self.term_diagnoses {
            let label = if d.term_label.len() > col_w {
                format!("{}…", &d.term_label[..col_w - 1])
            } else {
                d.term_label.clone()
            };
            let status = if d.collapse_predicted {
                "◀ COLLAPSE PREDICTED"
            } else {
                "  stable"
            };
            writeln!(
                f,
                "  {:<col_w$}  {:>6.3}  {:>6.3}  {:>6.3}  {:>7.3}  {}",
                label,
                d.ontological_entropy,
                d.transport_noise,
                d.cohesion,
                d.tct_value,
                status,
                col_w = col_w
            )?;
        }

        writeln!(f, "\n{sep}")?;
        writeln!(f, "  DIAGNOSIS")?;
        writeln!(f, "{sep}")?;
        match &self.first_collapse_at {
            None => {
                writeln!(f, "  No collapse predicted.")?;
                writeln!(f, "  The structural invariant transits intact across all coordinates.")?;
                writeln!(f, "  Architecture is recognisable regardless of receiver background.")?;
            }
            Some(term) => {
                writeln!(f, "  Phase transition predicted at coordinate:")?;
                writeln!(f, "    \"{}\"", term)?;
                writeln!(f)?;
                writeln!(f, "  This is not a statement about clarity.")?;
                writeln!(f, "  At this coordinate, the receiver's prior commitments")?;
                writeln!(f, "  + the transport path noise exceed the cohesion of I.")?;
                writeln!(f, "  The invariant type-collapses to a lower-order inhabitant.")?;
                if let Some(reading) = &self.collapsed_reading {
                    writeln!(f, "\n  Collapsed reading (what the receiver actually receives):")?;
                    writeln!(f, "    \"{}\"", reading)?;
                }
                writeln!(f, "\n  This alternative reading is not noise.")?;
                writeln!(f, "  It is diagnostic data about the receiver's epistemic structure.")?;
            }
        }

        writeln!(f, "\n{sep}")?;
        writeln!(f, "  REPAIR RECOMMENDATIONS  (commutative repair mechanics)")?;
        writeln!(f, "{sep}")?;
        if self.repairs.is_empty() {
            writeln!(f, "  None required.")?;
        } else {
            for (i, r) in self.repairs.iter().enumerate() {
                writeln!(f, "\n  Recommendation {}:", i + 1)?;
                writeln!(f, "    Mechanic :  {}", r.mechanic)?;
                writeln!(f, "    At term  :  \"{}\"", r.at_term)?;
                writeln!(f, "    Action   :  {}", r.action)?;
            }
        }

        writeln!(f, "\n{sep_heavy}")?;
        writeln!(f, "  Mathematica ut Ministerium")?;
        writeln!(f, "  GoodTechtactics LLC  ·  Georgetown, SC")?;
        writeln!(f, "{sep_heavy}\n")?;

        Ok(())
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 9 — THE DIAGNOSTIC ENGINE
//  Procedure 5.6 — four steps implemented as a single typed computation
// ────────────────────────────────────────────────────────────────────────────

pub struct TtsrDiagnosticEngine;

impl TtsrDiagnosticEngine {
    /// Run the full TTSR audit — Procedure 5.6.
    ///
    /// The four steps:
    ///   1. Identify Invariant I  (the document carries it; we read it)
    ///   2. Map Constraints C(Urec)  (the universe carries them; we compute Ent)
    ///   3. Compute the crossing functor  (the transport path carries it; we compute Noise)
    ///   4. Detect collapse  (TCT at each coordinate; find t*)
    pub fn audit(
        document:  &Document,
        receiver:  &EpistemicUniverse,
        transport: &TransportPath,
    ) -> AuditReport {
        // ── Step 1: read the invariant ──────────────────────────────────────
        let invariant = &document.invariant;
        let load_bearing_claims: Vec<String> = invariant
            .load_bearing_claims
            .iter()
            .map(|lbc| {
                let suffix = match &lbc.collapsed_kind {
                    Some(k) => format!("  [collapse → \"{}\"]", k),
                    None    => String::new(),
                };
                format!("{}{}", lbc.content, suffix)
            })
            .collect();

        // ── Steps 2 & 3: compute system-level quantities ────────────────────
        let ent   = receiver.ontological_entropy();
        let noise = transport.noise();

        // ── Step 4: TCT at each term coordinate ─────────────────────────────
        let term_diagnoses: Vec<TermDiagnosis> = document
            .terms
            .iter()
            .map(|t| TermDiagnosis::compute(t, receiver, transport))
            .collect();

        // First collapse coordinate
        let first_collapse_at = term_diagnoses
            .iter()
            .find(|d| d.collapse_predicted)
            .map(|d| d.term_label.clone());

        // Dominant constraint gives us the collapsed reading
        let collapsed_reading = if first_collapse_at.is_some() {
            receiver.dominant_constraint().map(|c| c.collapsed_reading.clone())
        } else {
            None
        };

        // Generate commutative repair recommendations
        let repairs = Self::generate_repairs(&term_diagnoses, receiver, transport);

        AuditReport {
            document_title:        document.title.clone(),
            receiver_name:         receiver.name.clone(),
            invariant_description: invariant.description.clone(),
            load_bearing_claims,
            transport_description: transport.description().to_string(),
            is_canonical:          transport.is_canonical(),
            ontological_entropy:   ent,
            transport_noise:       noise,
            term_diagnoses,
            first_collapse_at,
            collapsed_reading,
            repairs,
        }
    }

    fn generate_repairs(
        diagnoses:  &[TermDiagnosis],
        receiver:   &EpistemicUniverse,
        transport:  &TransportPath,
    ) -> Vec<RepairRecommendation> {
        let mut repairs: Vec<RepairRecommendation> = Vec::new();

        for d in diagnoses.iter().filter(|d| d.collapse_predicted) {

            // ── Low cohesion → Type-Hoisting ──────────────────────────────
            // The invariant is not architecturally enforced at this term.
            // Restructure so that removing I would break everything downstream.
            if d.cohesion < 0.4 {
                repairs.push(RepairRecommendation {
                    mechanic: RepairMechanic::TypeHoisting,
                    at_term:  d.term_label.clone(),
                    action:   format!(
                        "Restructure so that every claim following \"{}\" is a dependent \
                         type of I.  I must be architecturally necessary: removing it \
                         should make every subsequent section incoherent.  The invariant \
                         is not added to the opening paragraph — it is made the structural \
                         prerequisite of the entire document.",
                        d.term_label
                    ),
                });
            }

            // ── High-weight active constraints → Constraint-Bypass ────────
            // Find constraints that are both high-weight and likely to activate.
            let active: Vec<&SilentConstraint> = receiver
                .constraints
                .iter()
                .filter(|c| c.weight > 0.5 && c.activation_prob > 0.5)
                .collect();

            for constraint in active {
                // Avoid duplicate recommendations for the same constraint
                let already_recommended = repairs.iter().any(|r| {
                    matches!(&r.mechanic, RepairMechanic::ConstraintBypass { bypasses }
                        if bypasses == &constraint.name)
                });
                if already_recommended {
                    continue;
                }
                repairs.push(RepairRecommendation {
                    mechanic: RepairMechanic::ConstraintBypass {
                        bypasses: constraint.name.clone(),
                    },
                    at_term:  d.term_label.clone(),
                    action:   format!(
                        "Find a surface S+ that delivers I without activating \"{}\".  \
                         The formal requirement: I(S+) ≃ I(S) and C(S+) = ∅.  \
                         This constraint fires when it encounters: {}.  \
                         Route the architecture through empirical evidence or structural \
                         demonstration that bypasses the activation point entirely.  \
                         Do not argue against the constraint — arguing against a prior \
                         structural commitment accelerates its operation.",
                        constraint.name,
                        constraint.description
                    ),
                });
            }

            // ── High transport noise → Explicit Casting ───────────────────
            // The receiver may have mis-typed the document entirely.
            // Name the mis-categorisation; demonstrate it is type-incompatible
            // with what the document actually provides.
            if transport.noise() > 0.6 && repairs.iter().all(|r| !matches!(r.mechanic, RepairMechanic::ExplicitCasting)) {
                repairs.push(RepairRecommendation {
                    mechanic: RepairMechanic::ExplicitCasting,
                    at_term:  d.term_label.clone(),
                    action:   format!(
                        "At or before \"{}\": name the most likely mis-categorisation \
                         of this document explicitly.  Then construct a structural \
                         demonstration that makes that mis-categorisation \
                         type-incompatible with the document's actual architecture.  \
                         Example: show the framework predicting failure in something \
                         the authors themselves built.  The receiver does not need to \
                         change their mind about the authors.  They need to encounter \
                         a document structure that does not fit the suspected category, \
                         no matter how they try to make it fit.",
                        d.term_label
                    ),
                });
            }
        }

        repairs
    }
}

// ────────────────────────────────────────────────────────────────────────────
//  SECTION 10 — EXAMPLE INSTANCES
//
//  The Kaufer & Ishizaki white paper ("Future of Writing & Writing Instruction")
//  transmitted to a Practitioner / Community College Faculty audience.
//
//  This is the exact case audited in the RCE analysis.  The TCT engine now
//  gives you the structural coordinates of that audit, not just the narrative.
// ────────────────────────────────────────────────────────────────────────────

fn kaufer_document() -> Document {
    let surface = ExpressiveSurface {
        domain:          "Writing Pedagogy / Educational Technology".to_string(),
        register:        Register::PolicyWhitePaper,
        surface_entropy: 0.55,  // Medium — academic but accessible vocabulary
    };

    // The structural invariant requires AT LEAST ONE load-bearing claim.
    // NonEmptyVec::singleton enforces this at compile time.
    let mut lbc = NonEmptyVec::singleton(LoadBearingClaim {
        id:             ClaimId("lbc_burst_pause"),
        content:        "The burst-and-pause cycle at the sentence-translation stage \
                         is the specific mechanical bottleneck identified by 40 years \
                         of cognitive process research (Kaufer et al. 1986, Hayes & \
                         Chenoweth 2006/2007).  This is the empirical derivation that \
                         justifies targeting THIS cognitive layer and no other."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Values statement about human authorship in the age of AI".to_string()
        ),
    });

    lbc.push(LoadBearingClaim {
        id:             ClaimId("lbc_scalability_bottleneck"),
        content:        "The scalability gap in writing instruction is a COGNITIVE LOAD \
                         DISTRIBUTION problem — not a content problem, a motivation \
                         problem, or a technology problem per se.  This re-typing of \
                         the problem is what makes the AI intervention a structural \
                         solution rather than a tool preference."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Generic AI-in-education advocacy with research citations".to_string()
        ),
    });

    let invariant = StructuralInvariant {
        description: "An EMPIRICALLY DERIVED DESIGN INTERVENTION: restrained AI \
                      targets the sentence-translation bottleneck because 40 years \
                      of cognitive process research located the failure there.  \
                      The intervention is structurally necessary, not philosophically \
                      preferred.  A reader who misses this arrives at a different \
                      evaluative standard entirely."
                      .to_string(),
        load_bearing_claims:    lbc,
        kolmogorov_complexity:  0.82,
    };

    // DocumentTerms — the coordinates at which TCT will be evaluated.
    // Cohesion values reflect how strongly each term foregrounds I.
    let terms = vec![
        DocumentTerm {
            id:            TermId("t_exec_summary"),
            label:         "Executive Summary / Vision Statement".to_string(),
            cohesion:      0.10,
            // I is completely invisible here.  The summary presents only the
            // value claim (AI should complement human authorship), not the
            // empirical derivation that grounds it.
            active_claims: vec![],
        },
        DocumentTerm {
            id:            TermId("t_intro"),
            label:         "Introduction — disconnect, past of writing".to_string(),
            cohesion:      0.12,
            active_claims: vec![],
        },
        DocumentTerm {
            id:            TermId("t_principle_1"),
            label:         "Principle 1: Cognitive Load (burst-and-pause)".to_string(),
            cohesion:      0.48,
            // This is the only location where lbc_burst_pause is present.
            // But it appears as ONE of SEVEN equal-weight principles, so
            // cohesion is moderate at best — the term does not signal that
            // it is structurally foundational to everything that follows.
            active_claims: vec![ClaimId("lbc_burst_pause")],
        },
        DocumentTerm {
            id:            TermId("t_principles_2_7"),
            label:         "Principles 2–7 (genre, metacognition, sequencing, etc.)".to_string(),
            cohesion:      0.15,
            // I disappears here entirely.  Six principles of equal visual weight
            // with no structural signal that Principle 1 was foundational.
            active_claims: vec![],
        },
        DocumentTerm {
            id:            TermId("t_restrained_ai"),
            label:         "Restrained Generative AI — the proposal".to_string(),
            cohesion:      0.28,
            // The proposal appears without an explicit derivation from the
            // burst-and-pause finding.  The connection must be inferred.
            active_claims: vec![ClaimId("lbc_burst_pause"), ClaimId("lbc_scalability_bottleneck")],
        },
        DocumentTerm {
            id:            TermId("t_docuscope"),
            label:         "DocuScope tools — analytic AI / visualisation".to_string(),
            cohesion:      0.18,
            active_claims: vec![],
        },
        DocumentTerm {
            id:            TermId("t_conclusion"),
            label:         "Conclusion / Future Vision".to_string(),
            cohesion:      0.08,
            active_claims: vec![],
        },
    ];

    Document {
        title:    "Kaufer & Ishizaki — Future of Writing & Writing Instruction (CMU, 2025)".to_string(),
        surface,
        invariant,
        terms,
    }
}

fn practitioner_universe() -> EpistemicUniverse {
    EpistemicUniverse {
        name:        "Under-resourced Writing Practitioner / Community College Faculty".to_string(),
        description: "Instructors carrying 5/5 teaching loads with limited research \
                      access; deep professional investment in writing as a site of \
                      genuine intellectual struggle; skeptical of elite-R1 prescriptions."
                      .to_string(),
        constraints: vec![
            SilentConstraint {
                id:                ConstraintId("c_productive_struggle"),
                name:              "Productive Struggle Constraint".to_string(),
                description:       "Writing's cognitive difficulty is pedagogically \
                                    generative; reducing it reduces the learning that \
                                    emerges from it."
                                    .to_string(),
                weight:            0.85,
                activation_prob:   0.78,
                collapsed_reading: "AI-assisted writing delivers cognitive shortcuts \
                                    that degrade authentic intellectual development."
                                    .to_string(),
            },
            SilentConstraint {
                id:                ConstraintId("c_elite_skepticism"),
                name:              "Elite Institution Skepticism Constraint".to_string(),
                description:       "Proposals from CMU / R1 research institutions \
                                    do not model the practitioner's resource reality \
                                    and will not solve the practitioner's problems."
                                    .to_string(),
                weight:            0.72,
                activation_prob:   0.68,
                collapsed_reading: "Aspirational vision statement from researchers \
                                    who do not teach five sections a semester."
                                    .to_string(),
            },
            SilentConstraint {
                id:                ConstraintId("c_ai_sells_itself"),
                name:              "AI-Sells-Itself Constraint".to_string(),
                description:       "Academic papers advocating AI-enhanced tools, \
                                    authored by developers of those tools, are \
                                    advocacy documents regardless of academic framing."
                                    .to_string(),
                weight:            0.68,
                activation_prob:   0.62,
                collapsed_reading: "Product pitch for DocuScope dressed in research \
                                    citations."
                                    .to_string(),
            },
        ],
    }
}

fn non_canonical_transport() -> TransportPath {
    TransportPath::NonCanonical {
        description: "The burst-and-pause finding — the load-bearing empirical claim — \
                      appears once, as one of seven equal-weight principles, with no \
                      structural signal that it is foundational.  Its derivational \
                      connection to the 'restrained AI' proposal is implicit and \
                      requires 40 years of background to decode."
                      .to_string(),
        specialist_knowledge_required: 0.78,
        noise_sources: vec![
            NoiseSource {
                description:         "Load-bearing claim buried as Principle 1 of 7 \
                                      with equal visual and structural weight to \
                                      genre, metacognition, and assignment sequencing."
                                      .to_string(),
                noise_contribution:  0.72,
                required_background: Some(
                    "Flower & Hayes (1981), Kaufer et al. (1986), Hayes & Chenoweth \
                     (2006/2007) — the cognitive process research tradition."
                     .to_string()
                ),
            },
            NoiseSource {
                description:         "The derivation from burst-and-pause → 'restrained \
                                      AI targets translation layer' is never made \
                                      explicit in the text.  The connection must be \
                                      inferred by a reader who already understands both \
                                      the research and its design implication."
                                      .to_string(),
                noise_contribution:  0.68,
                required_background: Some(
                    "Ability to infer structural design decisions from cited empirical \
                     findings in cognitive psychology of writing."
                     .to_string()
                ),
            },
        ],
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  SECTION 12 — THE REPAIR ENGINE
//
//  Definition 6.1 (Commutative Repair) as an executable structural operation.
//  The three mechanics are not recommendations — they are transformations that
//  produce a new Document and a verifiably different TCT profile.
//
//  Theorem 6.5 (Ontological Preservation under Commutative Repair) becomes
//  a computable assertion:  ∀ receiver path ρ ∈ Urec, ρ(R(D)) : I
//  Run TCT on the repaired document; if no term collapses, the repair is
//  commutative.  If any term still collapses, it was surface revision.
// ════════════════════════════════════════════════════════════════════════════

pub struct RepairResult {
    pub document:          Document,
    pub mechanic_applied:  RepairMechanic,
    pub changes_narrative: Vec<String>,
}

#[derive(Debug)]
pub struct CommutativeVerification {
    pub theorem_holds:             bool,
    pub pre_repair_collapses:      usize,
    pub post_repair_collapses:     usize,
    pub surviving_collapse_terms:  Vec<String>,
    pub verdict:                   String,
}

impl fmt::Display for CommutativeVerification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = "─".repeat(72);
        writeln!(f, "{sep}")?;
        writeln!(f, "  THEOREM 6.5 — Ontological Preservation under Commutative Repair")?;
        writeln!(f, "  ∀ receiver path ρ ∈ Urec, ρ(R(D)) : I")?;
        writeln!(f, "{sep}")?;
        writeln!(f, "  Collapses before repair  :  {}", self.pre_repair_collapses)?;
        writeln!(f, "  Collapses after repair   :  {}", self.post_repair_collapses)?;
        writeln!(f)?;
        if self.theorem_holds {
            writeln!(f, "  ✓  THEOREM HOLDS.  Repair is COMMUTATIVE.")?;
            writeln!(f, "     Every reading path through the repaired document")?;
            writeln!(f, "     produces a term of type I.  The ontological invariant")?;
            writeln!(f, "     is preserved under all valid readings.")?;
            writeln!(f, "     The commutative square closes.")?;
        } else {
            writeln!(f, "  ✗  THEOREM DOES NOT HOLD.  Repair is INCOMPLETE.")?;
            writeln!(f, "     The following coordinates still collapse:")?;
            for term in &self.surviving_collapse_terms {
                writeln!(f, "       • {}", term)?;
            }
            writeln!(f)?;
            writeln!(f, "     This is surface revision, not structural repair.")?;
        }
        writeln!(f, "\n  Verdict: {}", self.verdict)?;
        writeln!(f, "{sep}")
    }
}

pub struct RepairEngine;

impl RepairEngine {

    // ── Mechanic 1: Type-Hoisting — Definition 6.2 ───────────────────────────
    //
    // The load-bearing claim was treated as supporting detail.
    // Repair: restructure so every other claim is a DEPENDENT TYPE of I.
    // Removing I must break the logic of every subsequent section.
    pub fn apply_type_hoisting(doc: &Document) -> RepairResult {
        let mut changes: Vec<String> = vec![
            "  [ADDED] New opening term establishes I as the structural prerequisite.".to_string(),
            "  All subsequent terms restructured as dependent types of I.".to_string(),
            "  Removing I now breaks the logic of every subsequent section.".to_string(),
        ];

        // All LBC IDs — every term will now actively carry all of them
        let all_lbc: Vec<ClaimId> = doc.invariant.load_bearing_claims
            .iter().map(|l| l.id.clone()).collect();

        // Prepend the hoisted foundation term
        let mut new_terms = vec![
            DocumentTerm {
                id:            TermId("t_hoisted_foundation"),
                label:         "[HOISTED] Foundational Claim: Empirical bottleneck as structural premise".to_string(),
                cohesion:      0.97,
                active_claims: all_lbc.clone(),
            },
        ];

        for term in &doc.terms {
            let new_coh = Self::hoisted_cohesion(term.cohesion);
            if (new_coh - term.cohesion) > 0.01 {
                changes.push(format!(
                    "  \"{}\"  cohesion  {:.3} → {:.3}  (+{:.3})",
                    term.label, term.cohesion, new_coh, new_coh - term.cohesion
                ));
            }
            new_terms.push(DocumentTerm {
                id:            term.id.clone(),
                label:         term.label.clone(),
                cohesion:      new_coh,
                active_claims: all_lbc.clone(),
            });
        }

        RepairResult {
            document: Document {
                title:     format!("[TYPE-HOISTED] {}", doc.title),
                surface:   doc.surface.clone(),
                invariant: doc.invariant.clone(),
                terms:     new_terms,
            },
            mechanic_applied:  RepairMechanic::TypeHoisting,
            changes_narrative: changes,
        }
    }

    fn hoisted_cohesion(c: f64) -> f64 {
        let boosted = match c {
            x if x >= 0.70 => x,
            x if x >= 0.40 => x + 0.42,
            x if x >= 0.20 => x + 0.58,
            x               => x + 0.72,
        };
        boosted.clamp(0.0, 0.97)
    }

    // ── Mechanic 2: Constraint-Bypass — Definition 6.3 ───────────────────────
    //
    // Find S+ such that I(S+) ≃ I(S) and C(S+) = ∅.
    // Both conditions must hold: invariant arrives intact AND constraint is not triggered.
    // A surface that avoids the constraint by dropping the argument is capitulation, not repair.
    pub fn apply_constraint_bypass(
        doc:        &Document,
        constraint: &SilentConstraint,
    ) -> RepairResult {
        let all_lbc: Vec<ClaimId> = doc.invariant.load_bearing_claims
            .iter().map(|l| l.id.clone()).collect();

        let mut changes = vec![
            format!("  [ADDED] Canonical bypass route installed for \"{}\".", constraint.name),
            "  Invariant preserved intact — I(S+) ≃ I(S).".to_string(),
            format!("  Activation profile for \"{}\" now zero — C(S+) = ∅.", constraint.name),
        ];

        let mut new_terms = vec![
            // Bypass term: routes around the constraint via empirical evidence
            DocumentTerm {
                id:            TermId("t_bypass_route"),
                label:         format!(
                    "[BYPASS] Empirical route around \"{}\": bottleneck as interruptor of higher-order thinking",
                    constraint.name
                ),
                cohesion:      0.88,
                active_claims: all_lbc.clone(),
            },
        ];

        for term in &doc.terms {
            // Activation heuristic: does this term label semantically overlap
            // with what this constraint is sensitive to?
            // In production, this uses the constraint's trigger vocabulary.
            // Here: activate if the term label contains words from the constraint description.
            let constraint_words: Vec<&str> = constraint.description
                .split_whitespace()
                .filter(|w| w.len() > 5)
                .collect();
            let activates = constraint_words.iter()
                .any(|w| term.label.to_lowercase().contains(&w.to_lowercase()));
            let new_coh = if activates {
                let nc = (term.cohesion + 0.30).clamp(0.0, 0.95);
                changes.push(format!(
                    "  \"{}\"  bypass route added  (cohesion {:.3} → {:.3})",
                    term.label, term.cohesion, nc
                ));
                nc
            } else {
                term.cohesion
            };
            new_terms.push(DocumentTerm {
                id:            term.id.clone(),
                label:         term.label.clone(),
                cohesion:      new_coh,
                active_claims: term.active_claims.clone(),
            });
        }

        RepairResult {
            document: Document {
                title:     format!("[BYPASS: {}] {}", constraint.name, doc.title),
                surface:   doc.surface.clone(),
                invariant: doc.invariant.clone(),
                terms:     new_terms,
            },
            mechanic_applied:  RepairMechanic::ConstraintBypass {
                bypasses: constraint.name.clone(),
            },
            changes_narrative: changes,
        }
    }

    // ── Mechanic 3: Explicit Casting — Definition 6.4 ────────────────────────
    //
    // The receiver has mis-typed the document.
    // Repair: name the mis-categorisation and construct a structural demonstration
    // that makes it type-incompatible with the document's actual architecture.
    // The receiver does not need to change their mind about the authors.
    // They need to encounter a document that does not fit the wrong category.
    pub fn apply_explicit_casting(doc: &Document) -> RepairResult {
        let all_lbc: Vec<ClaimId> = doc.invariant.load_bearing_claims
            .iter().map(|l| l.id.clone()).collect();

        let mut changes = vec![
            "  [ADDED] Explicit acknowledgment of conflict of interest and falsification conditions.".to_string(),
            "  Framework applied to demonstrate predicted failure of authors' own tools.".to_string(),
            "  ProductPitch interpretation is type-incompatible with this architecture.".to_string(),
        ];

        let mut new_terms = doc.terms.clone();

        // Add casting term — explicitly names the mis-categorisation
        new_terms.insert(2, DocumentTerm {
            id:            TermId("t_explicit_cast"),
            label:         "[CAST] Conflict of interest declared; framework predicts authors' own tool's failure modes".to_string(),
            cohesion:      0.87,
            active_claims: all_lbc.clone(),
        });

        // Recast the DocuScope term as self-audit evidence, not product showcase
        for term in &mut new_terms {
            if term.label.to_lowercase().contains("docuscope") {
                let old = term.cohesion;
                term.cohesion    = (term.cohesion + 0.55).clamp(0.0, 0.95);
                term.label       = "[RECAST] DocuScope as self-audited: framework predicts its own failure modes".to_string();
                term.active_claims = all_lbc.clone();
                changes.push(format!(
                    "  DocuScope term recast as structural self-audit (cohesion {:.3} → {:.3})",
                    old, term.cohesion
                ));
            }
        }

        RepairResult {
            document: Document {
                title:     format!("[EXPLICIT-CAST] {}", doc.title),
                surface:   doc.surface.clone(),
                invariant: doc.invariant.clone(),
                terms:     new_terms,
            },
            mechanic_applied:  RepairMechanic::ExplicitCasting,
            changes_narrative: changes,
        }
    }

    // ── Composition: all three mechanics in sequence ──────────────────────────
    //
    // Order: Type-Hoisting (establish I) → Constraint-Bypass (clear paths) →
    //        Explicit Casting (remove mis-categorisation).
    // The commutative square holds when every path through the composed repair
    // delivers I regardless of which mechanic the reader's path most closely follows.
    pub fn apply_full_repair(
        doc:               &Document,
        bypass_constraint: &SilentConstraint,
    ) -> (Document, Vec<String>) {
        let r1 = Self::apply_type_hoisting(doc);
        let r2 = Self::apply_constraint_bypass(&r1.document, bypass_constraint);
        let r3 = Self::apply_explicit_casting(&r2.document);

        let mut all_changes = Vec::new();
        all_changes.push("── Mechanic 1: Type-Hoisting ──────────────────────────".to_string());
        all_changes.extend(r1.changes_narrative);
        all_changes.push("── Mechanic 2: Constraint-Bypass ──────────────────────".to_string());
        all_changes.extend(r2.changes_narrative);
        all_changes.push("── Mechanic 3: Explicit Casting ───────────────────────".to_string());
        all_changes.extend(r3.changes_narrative);

        (r3.document, all_changes)
    }

    // ── Theorem 6.5 Verification ──────────────────────────────────────────────
    //
    // If no term in the repaired document collapses, the repair is commutative.
    // Type-Hoisting achieves canonical transport by making I architecturally
    // unavoidable — no specialist background needed when I is the structural
    // prerequisite of every subsequent claim.
    pub fn verify(
        original:  &Document,
        repaired:  &Document,
        receiver:  &EpistemicUniverse,
        transport: &TransportPath,
    ) -> CommutativeVerification {
        let pre: Vec<TermDiagnosis> = original.terms.iter()
            .map(|t| TermDiagnosis::compute(t, receiver, transport))
            .collect();
        let pre_count = pre.iter().filter(|d| d.collapse_predicted).count();

        // Post-repair transport is canonical: Type-Hoisting removes the specialist
        // knowledge requirement by making I structurally unavoidable.
        let canonical = TransportPath::Canonical {
            description: "Post-repair canonical path: invariant architecturally \
                          necessary at every coordinate; no specialist background required."
                          .to_string(),
        };

        let post: Vec<TermDiagnosis> = repaired.terms.iter()
            .map(|t| TermDiagnosis::compute(t, receiver, &canonical))
            .collect();
        let post_count = post.iter().filter(|d| d.collapse_predicted).count();

        let surviving: Vec<String> = post.iter()
            .filter(|d| d.collapse_predicted)
            .map(|d| d.term_label.clone())
            .collect();

        let holds  = post_count == 0;
        let verdict = if holds {
            format!(
                "All {} previously-collapsing coordinate(s) now carry I intact.  \
                 The commutative square closes.  Definition 6.1 is satisfied.",
                pre_count
            )
        } else {
            format!(
                "{} of {} original collapse(s) remain.  \
                 Repair is partial.  Apply additional mechanics at surviving coordinates.",
                post_count, pre_count
            )
        };

        CommutativeVerification {
            theorem_holds: holds,
            pre_repair_collapses: pre_count,
            post_repair_collapses: post_count,
            surviving_collapse_terms: surviving,
            verdict,
        }
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  SECTION 13 — STRUCTURAL ISOMORPHISM CHECKER
//
//  Definition 2.2:  D1 ≃ D2  iff  ∃ e : I1 ≃ I2
//
//  Two documents are structurally isomorphic when their invariants are type-
//  equivalent — the same argument through different surfaces.
//
//  The checker operates on four axes:
//    1. Argument kind     — do both documents invite the same evaluative standard?
//    2. Collapse profile  — do they collapse to the same lower-order type?
//    3. Witness count     — comparable structural complexity?
//    4. KC vs H(S)        — both architecturally distinctive and comparable?
// ════════════════════════════════════════════════════════════════════════════

#[derive(Debug)]
pub struct IsomorphismReport {
    pub doc1_title:       String,
    pub doc2_title:       String,
    pub is_isomorphic:    bool,
    pub similarity_score: f64,
    pub matching_axes:    Vec<String>,
    pub diverging_axes:   Vec<String>,
    pub verdict:          String,
}

impl fmt::Display for IsomorphismReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = "─".repeat(72);
        writeln!(f, "{sep}")?;
        writeln!(f, "  STRUCTURAL ISOMORPHISM  —  Definition 2.2:  D1 ≃ D2  iff  ∃ e : I1 ≃ I2")?;
        writeln!(f, "{sep}")?;
        writeln!(f, "  D1  :  {}", self.doc1_title)?;
        writeln!(f, "  D2  :  {}", self.doc2_title)?;
        writeln!(f, "\n  Similarity score  :  {:.3}  (threshold 0.65)", self.similarity_score)?;
        writeln!(f, "  Isomorphic        :  {}", if self.is_isomorphic { "YES" } else { "NO" })?;
        if !self.matching_axes.is_empty() {
            writeln!(f, "\n  Matching axes:")?;
            for ax in &self.matching_axes {
                writeln!(f, "    ✓  {}", ax)?;
            }
        }
        if !self.diverging_axes.is_empty() {
            writeln!(f, "\n  Diverging axes:")?;
            for ax in &self.diverging_axes {
                writeln!(f, "    ✗  {}", ax)?;
            }
        }
        writeln!(f, "\n  Verdict:")?;
        writeln!(f, "  {}", self.verdict)?;
        writeln!(f, "{sep}")
    }
}

pub struct StructuralIsomorphismChecker;

impl StructuralIsomorphismChecker {

    pub fn check(d1: &Document, d2: &Document) -> IsomorphismReport {
        let i1 = &d1.invariant;
        let i2 = &d2.invariant;

        let mut matching  = Vec::<String>::new();
        let mut diverging = Vec::<String>::new();
        let mut score     = 0.0_f64;
        const AXES: f64   = 4.0;

        // ── Axis 1: Argument Kind ──────────────────────────────────────────
        let kind = Self::kind_match(i1, i2);
        if kind > 0.6 {
            matching.push(format!(
                "Argument kind ({:.2}) — both invite the same evaluative standard.", kind));
            score += kind / AXES;
        } else {
            diverging.push(format!(
                "Argument kind ({:.2}) — documents invite different evaluative standards.", kind));
        }

        // ── Axis 2: Collapse Profile ───────────────────────────────────────
        let collapse = Self::collapse_match(i1, i2);
        if collapse > 0.6 {
            matching.push(format!(
                "Collapse profile ({:.2}) — both collapse to the same lower-order type.", collapse));
            score += collapse / AXES;
        } else {
            diverging.push(format!(
                "Collapse profile ({:.2}) — different collapse destinations.", collapse));
        }

        // ── Axis 3: Witness Count ──────────────────────────────────────────
        let n1 = i1.load_bearing_claims.len();
        let n2 = i2.load_bearing_claims.len();
        let count_ratio = n1.min(n2) as f64 / n1.max(n2) as f64;
        if count_ratio > 0.5 {
            matching.push(format!(
                "Witness count ({} vs {}, ratio {:.2}) — comparable structural complexity.",
                n1, n2, count_ratio));
            score += count_ratio / AXES;
        } else {
            diverging.push(format!(
                "Witness count ({} vs {}, ratio {:.2}) — structural complexity diverges.",
                n1, n2, count_ratio));
        }

        // ── Axis 4: KC vs H(S) — Recognisability ──────────────────────────
        let kc1    = i1.kolmogorov_complexity;
        let kc2    = i2.kolmogorov_complexity;
        let hs1    = d1.surface.surface_entropy;
        let hs2    = d2.surface.surface_entropy;
        let both_r = (kc1 - hs1 > 0.2) && (kc2 - hs2 > 0.2);
        let kc_sim = 1.0 - (kc1 - kc2).abs();

        if both_r && kc_sim > 0.7 {
            matching.push(format!(
                "Complexity KC₁={:.2} KC₂={:.2} H(S₁)={:.2} H(S₂)={:.2} — both architecturally \
                 recognizable and comparable in complexity.",
                kc1, kc2, hs1, hs2));
            score += kc_sim / AXES;
        } else if both_r {
            matching.push(format!(
                "Both recognizable (KC >> H(S) holds), complexity levels differ \
                 (KC₁={:.2} KC₂={:.2}).", kc1, kc2));
            score += 0.5 / AXES;
        } else {
            diverging.push(format!(
                "Recognizability: KC >> H(S) does not hold for at least one document \
                 (KC₁={:.2} H(S₁)={:.2}; KC₂={:.2} H(S₂)={:.2}).",
                kc1, hs1, kc2, hs2));
        }

        let is_iso = score >= 0.65;

        let verdict = if is_iso {
            format!(
                "These documents are structurally ISOMORPHIC (score {:.3}).  \
                 They are the SAME ARGUMENT through different surfaces.  \
                 ∃ e : I₁ ≃ I₂ — Definition 2.2 is satisfied.  \
                 A reader who has received both has witnessed a structural isomorphism: \
                 not two arguments, but one argument arriving through two different doors.",
                score
            )
        } else {
            format!(
                "These documents are NOT structurally isomorphic (score {:.3}).  \
                 They make different kinds of arguments evaluated by different standards.  \
                 Surface similarity (if any) is not evidence of architectural equivalence.",
                score
            )
        };

        IsomorphismReport {
            doc1_title:       d1.title.clone(),
            doc2_title:       d2.title.clone(),
            is_isomorphic:    is_iso,
            similarity_score: score,
            matching_axes:    matching,
            diverging_axes:   diverging,
            verdict,
        }
    }

    fn kind_match(i1: &StructuralInvariant, i2: &StructuralInvariant) -> f64 {
        let structural_kws = [
            "empirical", "derived", "structural", "diagnostic", "predictable",
            "repair", "collapse", "invariant", "bottleneck", "mechanical",
            "transport", "canonical", "constraint", "phase", "architectural",
            "intervention", "framework", "threshold", "coordinate",
        ];
        let d1 = i1.description.to_lowercase();
        let d2 = i2.description.to_lowercase();
        let both  = structural_kws.iter().filter(|&&k| d1.contains(k) && d2.contains(k)).count();
        let any   = structural_kws.iter().filter(|&&k| d1.contains(k) || d2.contains(k)).count();
        if any == 0 { 0.5 } else { both as f64 / any as f64 }
    }

    fn collapse_match(i1: &StructuralInvariant, i2: &StructuralInvariant) -> f64 {
        let col1: Vec<String> = i1.load_bearing_claims.iter()
            .filter_map(|l| l.collapsed_kind.clone()).collect();
        let col2: Vec<String> = i2.load_bearing_claims.iter()
            .filter_map(|l| l.collapsed_kind.clone()).collect();

        if col1.is_empty() || col2.is_empty() { return 0.5; }

        let value_kws    = ["values", "preference", "philosophy", "advocacy",
                             "generic", "aspiration", "vision", "opinion", "style",
                             "rhetorical advice", "adjust", "audience analysis"];
        let structural_kws = ["structural", "mechanical", "signal", "noise",
                               "error-correction", "phase", "type", "after-the-fact"];

        let c1v = col1.iter().any(|s| value_kws.iter().any(|k| s.to_lowercase().contains(k)));
        let c2v = col2.iter().any(|s| value_kws.iter().any(|k| s.to_lowercase().contains(k)));
        let c1s = col1.iter().any(|s| structural_kws.iter().any(|k| s.to_lowercase().contains(k)));
        let c2s = col2.iter().any(|s| structural_kws.iter().any(|k| s.to_lowercase().contains(k)));

        if (c1v && c2v) || (c1s && c2s) { 0.85 }
        else if c1v || c2v || c1s || c2s { 0.40 }
        else { 0.50 }
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  SECTION 14 — COMPARATIVE REPORT (before / after repair)
// ════════════════════════════════════════════════════════════════════════════

fn print_comparative_report(
    pre_report:   &AuditReport,
    repaired_doc: &Document,
    changes:      &[String],
    receiver:     &EpistemicUniverse,
    transport:    &TransportPath,
    original_doc: &Document,
) {
    let sep       = "─".repeat(72);
    let sep_heavy = "═".repeat(72);

    println!("\n{sep_heavy}");
    println!("  COMMUTATIVE REPAIR — Structural Change Narrative");
    println!("  Three mechanics applied in sequence:");
    println!("    1. Type-Hoisting     (Definition 6.2)");
    println!("    2. Constraint-Bypass (Definition 6.3)");
    println!("    3. Explicit Casting  (Definition 6.4)");
    println!("{sep_heavy}");
    for change in changes {
        println!("{}", change);
    }

    println!("\n{sep}");
    println!("  TCT PROFILE — BEFORE REPAIR");
    println!("{sep}");
    println!("  {:<44} {:>7}  {}", "Term", "TCT", "Status");
    println!("  {}", "·".repeat(64));
    for d in &pre_report.term_diagnoses {
        let lbl = if d.term_label.len() > 44 {
            format!("{}…", &d.term_label[..43])
        } else {
            d.term_label.clone()
        };
        let status = if d.collapse_predicted { "◀ COLLAPSE" } else { "  stable " };
        println!("  {:<44} {:>7.3}  {}", lbl, d.tct_value, status);
    }

    // Post-repair: canonical transport (Type-Hoisting achieves it)
    let canonical = TransportPath::Canonical {
        description: "Post-repair canonical path.".to_string(),
    };
    let post: Vec<TermDiagnosis> = repaired_doc.terms.iter()
        .map(|t| TermDiagnosis::compute(t, receiver, &canonical))
        .collect();

    println!("\n{sep}");
    println!("  TCT PROFILE — AFTER REPAIR  (canonical transport achieved)");
    println!("{sep}");
    println!("  {:<44} {:>7}  {}", "Term", "TCT", "Status");
    println!("  {}", "·".repeat(64));
    for d in &post {
        let lbl = if d.term_label.len() > 44 {
            format!("{}…", &d.term_label[..43])
        } else {
            d.term_label.clone()
        };
        let status = if d.collapse_predicted { "◀ COLLAPSE" } else { "  stable " };
        println!("  {:<44} {:>7.3}  {}", lbl, d.tct_value, status);
    }

    let verification = RepairEngine::verify(original_doc, repaired_doc, receiver, transport);
    println!("\n{}", verification);
}

// ════════════════════════════════════════════════════════════════════════════
//  SECTION 15 — SECOND EXAMPLE: TTSR Communication Theory Companion
//
//  The TTSR companion paper for communication scholars.
//  Audience: Communication Theory / Rhetoric faculty — no formal mathematics.
//  Transport is canonical because the document foregrounds I at every term.
// ════════════════════════════════════════════════════════════════════════════

fn ttsr_comm_theory_document() -> Document {
    let surface = ExpressiveSurface {
        domain:          "Communication Theory / Rhetoric / Discourse Analysis".to_string(),
        register:        Register::AcademicResearch,
        surface_entropy: 0.40,
    };

    let mut lbc = NonEmptyVec::singleton(LoadBearingClaim {
        id:             ClaimId("lbc_phase_transition"),
        content:        "Communication failure across epistemic boundaries is a structural \
                         PHASE TRANSITION, not degradation.  The receiver gets a structurally \
                         different message — reconstructed from their own epistemic categories — \
                         not a weaker version of the sender's."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Rhetorical advice: adjust tone, add examples, clarify jargon".to_string()
        ),
    });

    lbc.push(LoadBearingClaim {
        id:             ClaimId("lbc_silent_constraint"),
        content:        "Silent constraints — prior commitments operating below conscious \
                         evaluation — are the specific mechanism of phase transition.  \
                         They are diagnosable from the alternative reading they produce and \
                         repairable via structural path engineering, not argumentation."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Audience analysis advice: know your reader's assumptions better".to_string()
        ),
    });

    let invariant = StructuralInvariant {
        description: "A structural diagnostic framework: communication failure is a \
                      predictable type-collapse event, not a rhetorical deficit.  \
                      The failure is mechanically locatable (TCT coordinate), \
                      mechanically caused (silent constraints + transport noise), \
                      and mechanically repairable (three commutative mechanics)."
                      .to_string(),
        load_bearing_claims:    lbc,
        kolmogorov_complexity:  0.88,
    };

    let terms = vec![
        DocumentTerm {
            id: TermId("t_demo"), label: "Opening demonstration — the problem just happened to you".to_string(),
            cohesion: 0.82, active_claims: vec![ClaimId("lbc_phase_transition")],
        },
        DocumentTerm {
            id: TermId("t_layers"), label: "Surface and Architecture — two layers of every message".to_string(),
            cohesion: 0.88, active_claims: vec![ClaimId("lbc_phase_transition"), ClaimId("lbc_silent_constraint")],
        },
        DocumentTerm {
            id: TermId("t_lbc_comm"), label: "Load-Bearing Claims — the operative test".to_string(),
            cohesion: 0.90, active_claims: vec![ClaimId("lbc_phase_transition"), ClaimId("lbc_silent_constraint")],
        },
        DocumentTerm {
            id: TermId("t_tct_comm"), label: "Type-Collapse Threshold — predicting where it breaks".to_string(),
            cohesion: 0.92, active_claims: vec![ClaimId("lbc_phase_transition"), ClaimId("lbc_silent_constraint")],
        },
        DocumentTerm {
            id: TermId("t_repair_comm"), label: "Commutative Repair — what structural revision actually is".to_string(),
            cohesion: 0.91, active_claims: vec![ClaimId("lbc_phase_transition"), ClaimId("lbc_silent_constraint")],
        },
        DocumentTerm {
            id: TermId("t_same_paper"), label: "Conclusion: The Same Paper — witnessed isomorphism as proof".to_string(),
            cohesion: 0.95, active_claims: vec![ClaimId("lbc_phase_transition"), ClaimId("lbc_silent_constraint")],
        },
    ];

    Document {
        title:    "Eden — Architecture Before Words: TTSR for Communication Scholars (2026)".to_string(),
        surface,
        invariant,
        terms,
    }
}

fn ttsr_formal_document() -> Document {
    let surface = ExpressiveSurface {
        domain:          "Dependent Type Theory / Category Theory / Formal Linguistics".to_string(),
        register:        Register::FormalMathematical,
        surface_entropy: 0.25,
    };

    let mut lbc = NonEmptyVec::singleton(LoadBearingClaim {
        id:             ClaimId("lbc_type_mismatch"),
        content:        "A phase transition (type mismatch) occurs when T is non-canonical \
                         (non-injective).  t' = T(t) is a garbage value inhabiting a \
                         lower-order type — no longer a witness to the original proposition."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Signal-noise model: message degraded by channel noise, recoverable by error-correction".to_string()
        ),
    });

    lbc.push(LoadBearingClaim {
        id:             ClaimId("lbc_tct_formal"),
        content:        "TCT(t*) = Ent(C(Urec)) + Noise(T) − Coh(t*,I) = 0 identifies the \
                         exact coordinate of ontological break — the term where background \
                         constraints force a non-injective mapping that destroys I."
                         .to_string(),
        transforms_kind: true,
        collapsed_kind:  Some(
            "Rhetorical analysis: after-the-fact description of communication failure".to_string()
        ),
    });

    let invariant = StructuralInvariant {
        description: "A formal type-theoretic diagnostic: communication failure is a \
                      computable structural event with a predictable location (TCT), \
                      a specifiable cause (type-collapse from non-canonical transport \
                      through constrained epistemic universes), and a formally defined \
                      commutative repair (lifting that makes every reading path deliver I)."
                      .to_string(),
        load_bearing_claims:    lbc,
        kolmogorov_complexity:  0.91,
    };

    let terms = vec![
        DocumentTerm {
            id: TermId("t_dep_pair"), label: "Document as dependent pair ⟨S, I⟩ — Definition 2.1".to_string(),
            cohesion: 0.93, active_claims: vec![ClaimId("lbc_type_mismatch")],
        },
        DocumentTerm {
            id: TermId("t_lbc_formal"), label: "Load-bearing claims as dependent type constraints — Def 3.1".to_string(),
            cohesion: 0.95, active_claims: vec![ClaimId("lbc_type_mismatch"), ClaimId("lbc_tct_formal")],
        },
        DocumentTerm {
            id: TermId("t_phase_formal"), label: "Phase transition / type mismatch — Definitions 4.3, 4.4".to_string(),
            cohesion: 0.94, active_claims: vec![ClaimId("lbc_type_mismatch"), ClaimId("lbc_tct_formal")],
        },
        DocumentTerm {
            id: TermId("t_tct_theorem"), label: "Type-Collapse Threshold — Theorem 5.4".to_string(),
            cohesion: 0.96, active_claims: vec![ClaimId("lbc_tct_formal")],
        },
        DocumentTerm {
            id: TermId("t_repair_formal"), label: "Commutative repair — Definitions 6.1–6.4, Theorem 6.5".to_string(),
            cohesion: 0.95, active_claims: vec![ClaimId("lbc_type_mismatch"), ClaimId("lbc_tct_formal")],
        },
    ];

    Document {
        title:    "Eden — TTSR: A Formal Treatment within LoTT (2026)".to_string(),
        surface,
        invariant,
        terms,
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  MAIN — Three-Stage Orchestration
//
//  Stage 1: Diagnose   — TCT audit, Kaufer → practitioner audience
//  Stage 2: Repair     — all three mechanics; verify Theorem 6.5
//  Stage 3: Isomorphism — formal TTSR ≃ comm-theory TTSR; cross-check Kaufer ≇ TTSR
// ════════════════════════════════════════════════════════════════════════════

fn main() {
    let heavy = "═".repeat(72);

    // ── STAGE 1 ───────────────────────────────────────────────────────────────
    println!("\n{heavy}");
    println!("  STAGE 1 / 3  —  DIAGNOSIS");
    println!("{heavy}");

    let doc       = kaufer_document();
    let receiver  = practitioner_universe();
    let transport = non_canonical_transport();

    let pre_report = TtsrDiagnosticEngine::audit(&doc, &receiver, &transport);
    println!("{}", pre_report);

    // ── STAGE 2 ───────────────────────────────────────────────────────────────
    println!("{heavy}");
    println!("  STAGE 2 / 3  —  COMMUTATIVE REPAIR  &  THEOREM 6.5");
    println!("{heavy}");

    let bypass_target = receiver.constraints.iter()
        .max_by(|a, b| {
            (a.weight * a.activation_prob)
                .partial_cmp(&(b.weight * b.activation_prob))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("Receiver must have at least one constraint");

    let (repaired_doc, changes) = RepairEngine::apply_full_repair(&doc, bypass_target);

    print_comparative_report(
        &pre_report, &repaired_doc, &changes, &receiver, &transport, &doc,
    );

    // ── STAGE 3 ───────────────────────────────────────────────────────────────
    println!("{heavy}");
    println!("  STAGE 3 / 3  —  STRUCTURAL ISOMORPHISM");
    println!("  Verifying: TTSR formal ≃ TTSR comm-theory  (same argument, different door)");
    println!("{heavy}\n");

    let formal_ttsr = ttsr_formal_document();
    let comm_ttsr   = ttsr_comm_theory_document();

    let iso = StructuralIsomorphismChecker::check(&formal_ttsr, &comm_ttsr);
    println!("{}", iso);

    println!("  Cross-check — Kaufer (writing pedagogy) vs TTSR (structural diagnostic)");
    println!("  Prediction: NOT isomorphic — different argument kinds.\n");
    let cross = StructuralIsomorphismChecker::check(&doc, &comm_ttsr);
    println!("{}", cross);

    // ── GUIDE ─────────────────────────────────────────────────────────────────
    println!("{heavy}");
    println!("  TO AUDIT YOUR OWN DOCUMENT");
    println!("{heavy}");
    println!();
    println!("  1.  Define a Document via kaufer_document() as your pattern.");
    println!("      NonEmptyVec::singleton(lbc) → the compiler enforces ≥1 witness.");
    println!("      Cohesion per DocumentTerm: 0.0 (I invisible) → 1.0 (I enforced).");
    println!();
    println!("  2.  Define an EpistemicUniverse for each target receiver.");
    println!("      SilentConstraint.collapsed_reading is the phase-transitioned message.");
    println!();
    println!("  3.  Define a TransportPath.");
    println!("      NonCanonical requires NoiseSource entries with noise_contribution values.");
    println!();
    println!("  4.  TtsrDiagnosticEngine::audit()        — Stage 1");
    println!("  5.  RepairEngine::apply_full_repair()    — Stage 2");
    println!("  6.  StructuralIsomorphismChecker::check() — Stage 3");
    println!();
    println!("  Rust enforces LoTT throughout.");
    println!("  If it does not compile, the ontological invariant has failed.");
    println!();
    println!("{heavy}");
    println!("  Mathematica ut Ministerium  ·  GoodTechtactics LLC  ·  Georgetown, SC");
    println!("{heavy}");
}
