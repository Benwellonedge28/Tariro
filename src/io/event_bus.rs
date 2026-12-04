// src/event_bus.rs

//! Implements an asynchronous event bus for inter-module communication within the Tariro AGI.

use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use tokio::sync::broadcast;
// NEW: Import PqcMigrationRecommendation
use crate::quantum_security::threat_intelligence::PqcMigrationRecommendation;

// Define a generic AGIEvent enum that can encompass various system events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AGIEvent {
    // System Events
    SystemInitialized {
        version: String,
    },
    SystemStarted,
    SystemShutdown,
    ErrorOccurred {
        message: String,
        details: Option<String>,
    },
    // NEW: System alert for critical QSM events
    SystemAlert {
        message: String,
        component: String,
        severity: String,
    },
    // NEW: System status update for ongoing processes like PQC migration
    SystemStatusUpdate {
        message: String,
        component: String,
        status: String,
    },
    // NEW: Critical Alert from QSM
    CriticalSystemAlert {
        message: String,
    },

    // Admin/Control Events
    AdminCommandIssued {
        command_id: String,
        command_type: String,
        initiator: String,
    },
    AdminCommandCompleted {
        command_id: String,
        status: String,
        message: String,
    },
    AutonomyLevelChanged {
        affected_domain: String,
        old_autonomy_level: String,
        new_autonomy_level: String,
        reason: String,
        triggered_by_action_id: String,
    },
    PolicyUpdated {
        policy_id: String,
        action: String,
    },

    // Learning Events
    LearningInsightProcessed {
        insight_id: String,
        category: String,
    },
    KnowledgeAcquired {
        item_id: String,
        title: String,
        category: String,
    },
    KnowledgeGapIdentified {
        description: String,
    },

    // Project Management Events
    ProjectCreated {
        project_id: String,
        project_name: String,
    },
    ProjectUpdated {
        project_id: String,
        project_name: String,
        new_status: Option<String>,
    },
    TaskCreated {
        task_id: String,
        task_title: String,
        project_id: String,
    },
    TaskUpdated {
        task_id: String,
        task_title: String,
        new_status: Option<String>,
    },
    GoalProgressUpdated {
        goal_id: String,
        progress_pct: f32,
    },

    // Replication/Deployment Events
    ReplicationInitiated {
        request_id: String,
        target_name: String,
        deployment_target: String,
    },
    ReplicationStatusUpdated {
        request_id: String,
        new_status: String,
    },
    DeploymentCompleted {
        record_id: String,
        status: String,
    },

    // Multi-Agent/Swarm Events
    NanoAgentRegistered {
        agent_id: String,
        agent_type: String,
    },
    SwarmFormed {
        swarm_id: String,
        objective: String,
    },
    AgentTaskAssigned {
        agent_id: String,
        task_id: String,
    },

    // Communication Events
    MessageSent {
        sender: String,
        recipient: String,
        message_type: String,
    },
    MessageReceived {
        sender: String,
        recipient: String,
        message_type: String,
    },

    // Health/Monitoring Events
    SystemHealthWarning {
        component: String,
        level: String,
        message: String,
    },
    PerformanceMetricRecorded {
        metric_name: String,
        value: f64,
    },

    // Custom/Extension Events
    CustomEvent {
        event_type: String,
        payload: serde_json::Value,
    },

    // NEW: Quantum Security Module Events
    PqcMigrationRequired {
        recommendation: PqcMigrationRecommendation,
    },
    PqcMigrationCompleted {
        threat_id: String,
        status: String,
    },

    // NEW: IDE Bridge Events
    IDEEvent {
        message: String,
        file_path: Option<String>,
        event_type: String,
    },
}

/// The `EventBus` facilitates publish-subscribe communication between different AGI modules.
/// Modules can send events to the bus, and other modules can subscribe to specific event types.
pub struct EventBus {
    sender: broadcast::Sender<AGIEvent>,
}

impl EventBus {
    /// Creates a new `EventBus` instance.
    /// `capacity` determines how many messages can be buffered.
    pub fn new(capacity: usize) -> Self {
        let (sender, _receiver) = broadcast::channel(capacity);
        EventBus { sender }
    }

    /// Publishes an event to the bus.
    pub async fn publish(&self, event: AGIEvent) {
        //println!("[EventBus] Publishing event: {:?}", event); // Use info! or debug! for logging in real system
        if let Err(e) = self.sender.send(event.clone()) {
            eprintln!(
                "[EventBus] Failed to publish event: {:?}. Error: {}",
                event, e
            ); // Use error! for logging
        }
    }

    /// Subscribes to the event bus, returning a receiver.
    pub fn subscribe(&self) -> broadcast::Receiver<AGIEvent> {
        self.sender.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum_security::threat_intelligence::{QuantumThreat, ThreatSeverity};
    use std::sync::Arc;
    use tokio::sync::broadcast;

    /// Asserts that a subscriber observes the three events published by
    /// `test_event_bus_publish_subscribe`, in publication order.
    async fn assert_published_event_sequence(receiver: &mut broadcast::Receiver<AGIEvent>) {
        let first = receiver.recv().await.expect("first event");
        assert!(matches!(first, AGIEvent::SystemStarted));

        let second = receiver.recv().await.expect("second event");
        assert!(
            matches!(
                second,
                AGIEvent::AdminCommandIssued { command_id, command_type, initiator }
                    if command_id == "cmd-123"
                        && command_type == "test_command"
                        && initiator == "test_module"
            ),
            "second event should be the admin command"
        );

        let third = receiver.recv().await.expect("third event");
        assert!(
            matches!(
                third,
                AGIEvent::PqcMigrationRequired { recommendation }
                    if recommendation.threat_id == "threat-xyz"
                        && recommendation.urgency == ThreatSeverity::Critical
                        && recommendation.recommended_algorithm_suite == "Kyber-768"
            ),
            "third event should be the PQC migration recommendation"
        );
    }

    #[tokio::test]
    async fn test_event_bus_publish_subscribe() {
        let event_bus = EventBus::new(16);
        let mut receiver1 = event_bus.subscribe();
        let mut receiver2 = event_bus.subscribe();

        // NEW: Test PqcMigrationRequired event
        let threat = QuantumThreat::new("threat-xyz", "ECDH", 128, ThreatSeverity::Critical);
        let migration_rec = threat.to_migration_recommendation();

        event_bus.publish(AGIEvent::SystemStarted).await;
        event_bus
            .publish(AGIEvent::AdminCommandIssued {
                command_id: "cmd-123".to_string(),
                command_type: "test_command".to_string(),
                initiator: "test_module".to_string(),
            })
            .await;
        event_bus
            .publish(AGIEvent::PqcMigrationRequired { recommendation: migration_rec })
            .await;

        // Receiver 1 should get all events
        assert_published_event_sequence(&mut receiver1).await;

        // Receiver 2 should also get all events
        assert_published_event_sequence(&mut receiver2).await;
    }

    #[tokio::test]
    async fn test_event_bus_capacity() {
        // A subscriber that keeps up with the publisher receives every event, even with
        // the smallest possible capacity.
        let event_bus = EventBus::new(1);
        let mut receiver = event_bus.subscribe();

        event_bus.publish(AGIEvent::SystemStarted).await;
        assert!(
            matches!(receiver.recv().await, Ok(AGIEvent::SystemStarted)),
            "A subscriber that keeps up should not lose events"
        );

        event_bus.publish(AGIEvent::SystemShutdown).await;
        assert!(
            matches!(receiver.recv().await, Ok(AGIEvent::SystemShutdown)),
            "A subscriber that keeps up should not lose events"
        );

        // A subscriber that falls behind is told that it lagged instead of being handed
        // events that were already dropped from the buffer.
        let lagging_bus = EventBus::new(1);
        let mut lagging_receiver = lagging_bus.subscribe();
        lagging_bus.publish(AGIEvent::SystemStarted).await;
        lagging_bus.publish(AGIEvent::SystemShutdown).await;
        lagging_bus
            .publish(AGIEvent::SystemInitialized { version: "1.0".to_string() })
            .await;
        assert!(
            matches!(
                lagging_receiver.recv().await,
                Err(broadcast::error::RecvError::Lagged(_))
            ),
            "A subscriber that falls behind should be told that it lagged"
        );

        // A new subscriber only receives events published after it subscribed.
        let new_bus = EventBus::new(10);
        let mut new_receiver = new_bus.subscribe();
        let test_event = AGIEvent::CustomEvent {
            event_type: "test".to_string(),
            payload: serde_json::Value::Null,
        };
        new_bus.publish(test_event).await;
        assert!(
            matches!(
                new_receiver.recv().await,
                Ok(AGIEvent::CustomEvent { event_type, .. }) if event_type == "test"
            ),
            "A new subscriber should receive events published after it subscribed"
        );
    }

    #[tokio::test]
    async fn test_event_bus_multiple_publishers() {
        let event_bus = Arc::new(EventBus::new(10));
        let mut receiver = event_bus.subscribe();

        let publisher1_bus = event_bus.clone();
        let publisher2_bus = event_bus.clone();

        let handle1 = tokio::spawn(async move {
            publisher1_bus
                .publish(AGIEvent::CustomEvent {
                    event_type: "publisher1".to_string(),
                    payload: serde_json::Value::String("hello".to_string()),
                })
                .await;
        });

        let handle2 = tokio::spawn(async move {
            publisher2_bus
                .publish(AGIEvent::CustomEvent {
                    event_type: "publisher2".to_string(),
                    payload: serde_json::Value::String("world".to_string()),
                })
                .await;
        });

        handle1.await.unwrap();
        handle2.await.unwrap();

        // Receive both events (order might vary)
        let mut events = Vec::new();
        events.push(receiver.recv().await.unwrap());
        events.push(receiver.recv().await.unwrap());

        assert_eq!(events.len(), 2);
        assert!(events.iter().any(
            |e| matches!(e, AGIEvent::CustomEvent { event_type, .. } if event_type == "publisher1")
        ));
        assert!(events.iter().any(
            |e| matches!(e, AGIEvent::CustomEvent { event_type, .. } if event_type == "publisher2")
        ));
    }
}
