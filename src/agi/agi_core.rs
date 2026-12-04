// src/agi_core.rs
// AGI Core module - simplified tests for Tariro AGI

#[cfg(test)]
mod tests {
    use crate::autonomy::AutonomyLevel;
    use crate::config::AGIConfig;
    use crate::event_bus::{AGIEvent, EventBus};
    use crate::telemetry::{TelemetryEvent, TelemetryLogger};
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn test_agi_core_basic_initialization() {
        let config = AGIConfig::default();
        // The receiver is kept alive so the logger stays connected to its channel.
        let (tx, _rx) = mpsc::channel(10);
        let telemetry_logger = TelemetryLogger::with_sender(tx);

        let event_bus = EventBus::new(16);

        // The default configuration carries the autonomy level read by the policy engine.
        assert_eq!(
            config.get_setting("autonomy.default_level").as_deref(),
            Some("suggest_only")
        );
        assert!(telemetry_logger.is_initialized());

        // The event bus is usable as soon as it has been constructed.
        let mut receiver = event_bus.subscribe();
        event_bus.publish(AGIEvent::SystemStarted).await;
        assert!(
            matches!(receiver.recv().await, Ok(AGIEvent::SystemStarted)),
            "Event bus should deliver published events"
        );
    }

    #[tokio::test]
    async fn test_event_bus_functionality() {
        let event_bus = EventBus::new(4);
        let mut receiver = event_bus.subscribe();

        // Send a test event
        let event = AGIEvent::ErrorOccurred {
            message: "test error".to_string(),
            details: Some("test context".to_string()),
        };

        event_bus.publish(event).await;

        // The subscriber must observe the published event.
        let received = receiver
            .recv()
            .await
            .expect("Event should have been received");
        assert!(
            matches!(
                received,
                AGIEvent::ErrorOccurred { message, details }
                    if message == "test error" && details.as_deref() == Some("test context")
            ),
            "Event should have been received"
        );
    }

    #[tokio::test]
    async fn test_telemetry_logging() {
        let (tx, mut rx) = mpsc::channel(100);
        let logger = TelemetryLogger::with_sender(tx);

        logger.log_info("test_source", "Test info message").await;
        logger
            .log_warning("test_source", "Test warning message")
            .await;
        logger.log_error("test_source", "Test error message").await;

        // Verify events were sent
        let mut count = 0;
        while let Some(entry) = rx.recv().await {
            match entry.event {
                TelemetryEvent::AGIAction { action_type, .. } => {
                    assert_eq!(action_type, "[test_source] Test info message");
                    count += 1;
                }
                TelemetryEvent::SystemHealthWarning { component, level, message } => {
                    assert_eq!(component, "test_source");
                    assert_eq!(level, "warning");
                    assert_eq!(message, "Test warning message");
                    count += 1;
                }
                TelemetryEvent::ErrorOccurred { message, .. } => {
                    assert_eq!(message, "[test_source] Test error message");
                    count += 1;
                }
                _ => {}
            }
            if count >= 3 {
                break;
            }
        }
        assert_eq!(count, 3, "Should have received 3 telemetry events");
    }

    #[tokio::test]
    async fn test_autonomy_levels() {
        // Test different autonomy levels
        let levels = vec![
            AutonomyLevel::FullAuto,
            AutonomyLevel::SuggestOnly,
            AutonomyLevel::HumanRequired,
        ];

        for level in levels {
            // The configuration stores the autonomy level as a setting.
            let mut config = AGIConfig::default();
            let level_name = level.to_string();
            config.update_setting("autonomy.default_level", &level_name);
            assert_eq!(
                config.get_setting("autonomy.default_level"),
                Some(level_name)
            );
        }
    }

    #[tokio::test]
    async fn test_config_serialization() {
        let config = AGIConfig::default();
        let serialized = serde_json::to_string(&config).expect("Failed to serialize config");
        let deserialized: AGIConfig =
            serde_json::from_str(&serialized).expect("Failed to deserialize config");
        assert_eq!(
            config.get_setting("autonomy.default_level"),
            deserialized.get_setting("autonomy.default_level")
        );
        assert_eq!(&config.system_name, &deserialized.system_name);
        assert_eq!(config.api_port, deserialized.api_port);
    }
}
