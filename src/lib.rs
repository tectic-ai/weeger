//! weeger is the feedback layer of the tectic suite.
//!
//! - takeln runs the agent: durable steps, approval gates, budgets.
//! - Reede governs it and proves what it did: leash, signed receipts.
//! - weeger learns from the people who correct it: signals, judgements, lessons.
//!
//! weeger builds on Reede: errors, the governed gateway, outbound sends and the receipt a
//! signal is about are Reede's types.
//!
//! Start with `examples/feedback.rs`.

#![forbid(unsafe_code)]

/// The error type every fallible call here returns.
pub use reede::error;
pub use reede::ReedeError;

pub mod attention_budget;
pub mod attribution;
pub mod bands;
pub mod consumer;
pub mod correction;
pub mod fork;
pub mod golden;
pub mod govern;
pub mod honesty;
pub mod hygiene;
pub mod inquiry;
pub mod lesson_application;
pub mod memory;
pub mod producer;
pub mod promotion;
pub mod rating;
pub mod reducer;
pub mod replay_input;
pub mod role;
pub mod signal;
pub mod subject;
pub mod surface;
pub mod telemetry_probe;

pub use attention_budget::{
    AskDecision, AttentionBudget, AttentionBudgetPolicy, InMemoryAttentionBudget,
};
pub use attribution::{
    apply_attribution, vet_outcome, AttributionOutcome, AttributionRequest, NeverAttributes,
    RoleAttributor, RoleOutput,
};
pub use bands::{Band, BandClassifier, BandPlan, BandRecord, EscalateEverything, MemoryRound};
pub use consumer::{
    failure_evidence, AppliedLesson, ConsumerStore, FailureEvidence, InMemoryConsumerStore,
    LessonDelta, LessonProposer, LessonStatus,
};
pub use correction::{
    correction_signals, sectioned_diff, sectionize, CorrectionSignalContext, Section,
    SectionChange, SectionChangeKind,
};
pub use fork::{Destination, MemoryRefusal, Routing, SignalFork};
pub use golden::{
    evaluate_promotion, judge_case, similarity, CandidateRunner, CaseVerdict, DeterministicJudge,
    EvalHarness, EvalJudge, EvalReport, GoldenCase, GoldenSet, GoldenStore, InMemoryGoldenStore,
    PromoteVerdict,
};
pub use govern::{
    apply_lesson_delta, notify_respondent, respondent_notify_idempotency_key, GovernedWrite,
    NotifyOutcome, RespondentNotice, LEGACY_TOOL_APPLY_LESSON_DELTA, TOOL_APPLY_LESSON_DELTA,
    TOOL_NOTIFY_RESPONDENT,
};
pub use honesty::{
    apply_verdict, assess, golden_case_from_signal, MemoryVerdict, ReplayManifest, ReplayMode,
    MIN_IMPROVEMENT,
};
pub use hygiene::{
    apply_default_ttl, assert_permanent, effective_weight, is_retrievable, reinforce,
    HygienePolicy, ProvenanceEntry, RetractionCause, RetractionRecord,
};
pub use inquiry::{
    dismissal_signal, is_inquiry_source, may_notify_respondent, record_dismissal, DismissalContext,
    DismissalReason, InMemoryWriteBackStore, UntrustedResponseText, WriteBackLink, WriteBackStore,
    INQUIRY_SOURCE, INQUIRY_SOURCE_NEUTRAL, INQUIRY_SOURCE_VERSION,
};
pub use memory::{
    cosine_similarity, rank_by_similarity, InMemoryMemoryStore, Memory, MemoryBuilder, MemoryKind,
    MemoryQuery, MemoryStore,
};
pub use producer::{InMemoryWatermarkStore, SignalProducer, WatermarkStore};
pub use promotion::{
    correction_body, corroboration_count, decide, trust_tier, PromotionDecision, PromotionPolicy,
    PromotionRefusal, TrustTier,
};
pub use rating::{
    RatingProducer, RatingSubmission, RatingVote, RATING_SOURCE, RATING_SOURCE_VERSION,
};
pub use reducer::{
    Classifier, InMemoryJudgementStore, Judgement, JudgementStore, KeywordClassifier,
    MappingReducer, MappingRule, ReductionScope,
};
pub use role::{ProducerRoles, RoleKey, RoleRegistry, ROLE_KEY_SEPARATOR};
pub use signal::{
    InMemorySignalStore, LatencyClass, Signal, SignalKind, SignalStore, SIGNAL_ID_PREFIX,
};
pub use subject::{
    frontmatter_value, header_value, pr_body_marker, subject_from_header, url_param_value,
    ArtifactKind, InMemorySubjectStore, Subject, SubjectStore, SUBJECT_ID_PREFIX,
};
pub use surface::{
    CapabilityView, DimensionBaseline, DimensionScore, JudgementDrilldown, ProducerInfo,
    ReedeSurface, SubjectView, TimelineSignal,
};
pub use telemetry_probe::{
    InMemoryTelemetrySource, ProbeReport, SufficiencyDecision, SufficiencyGate, SufficiencyPolicy,
    TelemetryObservation, TelemetrySource,
};
