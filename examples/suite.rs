//! One reply, all three parts of the tectic suite.
//!
//! Run: `cargo run --example suite`
//!
//! - takeln runs draft -> review -> send, and pauses at review for a person;
//! - Reede reserves the budget before the send and signs a receipt after it;
//! - weeger turns the person's edit into a signal about that same receipt.
//!
//! The agent, the reviewer's edit and the send are scripted stand-ins, and the
//! stores and signing key live in memory. No network, no files.

use async_trait::async_trait;
use reede::ledger::{InMemoryLedger, Ledger};
use reede::receipt::{
    emit_execution_receipt, verify_chain_from_genesis, verify_receipt_two_tier, ExecutionReceipt,
    InMemoryReceiptSigner, InMemoryReceiptStore,
};
use serde_json::json;
use std::sync::Arc;
use takeln::{
    Graph, GraphError, InMemoryCheckpointer, Node, NodeContext, NodeOutput, ResumeContext,
    ResumeMode, YieldRequest,
};
use uuid::Uuid;
use weeger::correction::{
    correction_signals_with_context, sectioned_diff, CorrectionSignalContext,
};
use weeger::subject::{ArtifactKind, Subject};

const TENANT: &str = "tenant-example";
const RUN: &str = "refund-1";
const COST: i64 = 25;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Reply {
    draft: String,
    sent: String,
    receipt: Option<ExecutionReceipt>,
}

struct Draft;

#[async_trait]
impl Node<Reply> for Draft {
    async fn call(
        &self,
        _: NodeContext,
        mut state: Reply,
    ) -> Result<NodeOutput<Reply>, GraphError> {
        state.draft = "## Refund\nYour refund arrives within 24 hours.\n".to_string();
        Ok(NodeOutput::bare(state))
    }
}

/// Pauses the run until a person returns the text to send.
struct Review;

#[async_trait]
impl Node<Reply> for Review {
    async fn call(
        &self,
        ctx: NodeContext,
        mut state: Reply,
    ) -> Result<NodeOutput<Reply>, GraphError> {
        let Some(answer) = &ctx.resumed_input else {
            let ask = YieldRequest::new("review", "Send this reply?")
                .with_schema(json!({ "type": "string" }))
                .with_resume_mode(ResumeMode::ReEntry);
            return Err(GraphError::Yield(ask));
        };
        state.sent = answer
            .as_str()
            .ok_or_else(|| GraphError::Fatal("the review must be text".to_string()))?
            .to_string();
        Ok(NodeOutput::bare(state))
    }
}

/// The governed step: no reservation, no send; and every send leaves a receipt.
struct Send {
    ledger: Arc<InMemoryLedger>,
    signer: Arc<InMemoryReceiptSigner>,
    store: InMemoryReceiptStore,
    subject_id: String,
}

#[async_trait]
impl Node<Reply> for Send {
    async fn call(
        &self,
        _: NodeContext,
        mut state: Reply,
    ) -> Result<NodeOutput<Reply>, GraphError> {
        let fatal = |e: reede::error::ReedeError| GraphError::Fatal(e.to_string());
        let task = Uuid::new_v4();
        let reservation = self
            .ledger
            .reserve(task, TENANT, COST)
            .await
            .map_err(fatal)?;
        // A real host would send `state.sent` here.
        self.ledger.deduct(reservation, COST).await.map_err(fatal)?;
        let receipt = emit_execution_receipt(
            self.signer.as_ref(),
            &self.store,
            task,
            TENANT,
            "sent one refund reply",
            COST,
            0,
            COST,
            Some(self.subject_id.clone()),
        )
        .await
        .map_err(fatal)?;
        state.receipt = Some(receipt);
        Ok(NodeOutput::bare(state))
    }
}

fn graph(credits: i64, signer: &Arc<InMemoryReceiptSigner>, subject: &Subject) -> Graph<Reply> {
    let ledger = Arc::new(InMemoryLedger::new());
    ledger.set_balance(TENANT, credits);
    Graph::builder()
        .node("draft", Draft)
        .node("review", Review)
        .node(
            "send",
            Send {
                ledger,
                signer: signer.clone(),
                store: InMemoryReceiptStore::new(),
                subject_id: subject.id.clone(),
            },
        )
        .edge("draft", "review")
        .edge("review", "send")
        .edge("send", "__END__")
        .build()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let signer = Arc::new(InMemoryReceiptSigner::generate_random());
    let subject = Subject::mint(TENANT, ArtifactKind::Email);
    let checkpoints = InMemoryCheckpointer::new();
    let answer = |text: &str| (json!(text), ResumeContext::new("reviewer@example.com"));

    let run = graph(100, &signer, &subject);
    let paused = run
        .run(RUN, Reply::default(), "draft", &checkpoints, None)
        .await?;
    assert!(paused.sent.is_empty() && paused.receipt.is_none());
    println!("takeln  paused before sending, waiting for a person");

    let edited = paused.draft.replace("24 hours", "5 to 10 business days");
    let (input, who) = answer(&edited);
    let reply = run
        .resume_with_input(RUN, "review", input, who, &checkpoints, None)
        .await?
        .ok_or("the run has no checkpoint")?;
    println!("takeln  resumed with the reviewer's edit and finished");

    let receipt = reply.receipt.ok_or("the send left no receipt")?;
    let key = signer.verifying_key();
    verify_chain_from_genesis(std::slice::from_ref(&receipt), None)?;
    verify_receipt_two_tier(&receipt, &key)?;
    println!(
        "reede   receipt 1 verifies: {} credits",
        receipt.credits_spent
    );

    let mut forged = receipt.clone();
    forged.credits_spent = 1;
    assert!(verify_receipt_two_tier(&forged, &key).is_err());
    println!("reede   the same receipt edited to 1 credit is rejected");

    let signals = correction_signals_with_context(
        CorrectionSignalContext {
            tenant_id: TENANT,
            subject_id: &subject.id,
            agent_id: "support-writer",
            capability: "refund-replies",
            source_version: "1",
            run_id: RUN,
            role: "refund-replies/draft",
        },
        &sectioned_diff(&reply.draft, &reply.sent),
    );
    assert_eq!(signals.len(), 1);
    assert_eq!(Some(&signals[0].subject_id), receipt.subject_id.as_ref());
    println!("weeger  the edit is 1 signal about the reply on that receipt");

    // The same graph with too little credit: approved by a person, refused by Reede.
    let broke = graph(COST - 1, &signer, &subject);
    broke
        .run("refund-2", Reply::default(), "draft", &checkpoints, None)
        .await?;
    let (input, who) = answer(&edited);
    let refused = broke
        .resume_with_input("refund-2", "review", input, who, &checkpoints, None)
        .await;
    let why = refused.err().ok_or("the send went through")?.to_string();
    assert!(why.contains("Budget exhausted"), "{why}");
    println!("reede   a second run without enough credits is refused before sending");
    Ok(())
}
