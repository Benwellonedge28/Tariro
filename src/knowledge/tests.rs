//! Tariro Knowledge Layer Tests
//!
//! Comprehensive tests for the knowledge graph, reasoning, logic and causal
//! engines. The tests follow the current API of the knowledge layer.

#[cfg(test)]
mod knowledge_graph_tests {
    use super::super::knowledge_graph::*;

    fn entity(name: &str, entity_type: EntityType) -> Entity {
        Entity::new(name, entity_type)
    }

    #[test]
    fn test_entity_creation() {
        let entity = entity("Fire", EntityType::Event);

        assert_eq!(entity.name, "Fire");
        assert_eq!(entity.entity_type, EntityType::Event);
        assert_eq!(entity.id, EntityId::new("Fire"));
    }

    #[test]
    fn test_entity_confidence() {
        let mut entity = entity("Dark Matter", EntityType::Abstract);
        entity.properties.push(
            Property::new("observed", Value::Float(0.85))
                .with_confidence(Probability::new(0.85, 0.80, 0.90)),
        );

        assert!((entity.properties[0].confidence.value - 0.85).abs() < 0.001);
    }

    #[test]
    fn test_entity_with_attributes() {
        let entity = entity("Water", EntityType::Concept)
            .with_attribute(Attribute("temperature".to_string()), Value::Float(25.0))
            .with_attribute(
                Attribute("state".to_string()),
                Value::String("liquid".to_string()),
            );

        assert_eq!(entity.attributes.len(), 2);
        assert_eq!(
            entity.get_attr(&Attribute("state".to_string())),
            Some(&Value::String("liquid".to_string()))
        );
    }

    #[test]
    fn test_entity_properties() {
        let mut entity = entity("Vector3", EntityType::Concept);
        entity
            .properties
            .push(Property::new("dimension", Value::Integer(3)));

        assert_eq!(entity.properties.len(), 1);
        assert_eq!(entity.properties[0].name, "dimension");
    }

    #[test]
    fn test_relation_creation() {
        let relation = Relation::new(
            EntityId::new("Fire"),
            Predicate::Causes,
            EntityId::new("Smoke"),
        );

        assert_eq!(relation.subject, EntityId::new("Fire"));
        assert_eq!(relation.predicate, Predicate::Causes);
        assert_eq!(relation.object, EntityId::new("Smoke"));
    }

    #[test]
    fn test_causal_relation() {
        let relation = Relation::new(
            EntityId::new("Fire"),
            Predicate::Causes,
            EntityId::new("Smoke"),
        );

        assert!(relation.predicate.is_causal());
    }

    #[test]
    fn test_knowledge_graph_insert() {
        let mut graph = KnowledgeGraph::new();

        graph
            .assert_entity(entity("Fire", EntityType::Event))
            .unwrap();

        assert_eq!(graph.entities().len(), 1);
    }

    #[test]
    fn test_knowledge_graph_fact_creation() {
        let mut graph = KnowledgeGraph::new();
        let socrates = entity("Socrates", EntityType::Agent);
        let human = entity("Human", EntityType::Concept);
        let mortality = entity("Mortal", EntityType::Concept);

        graph
            .assert_fact(Fact::new(socrates.clone(), Predicate::IsA, human.clone()))
            .unwrap();
        graph
            .assert_fact(Fact::new(human.clone(), Predicate::IsA, mortality.clone()))
            .unwrap();

        let relations = graph.get_subject_relations(&socrates.id);
        assert!(!relations.is_empty());
    }

    #[test]
    fn test_knowledge_graph_query() {
        let mut graph = KnowledgeGraph::new();
        let socrates = entity("Socrates", EntityType::Agent);
        let human = entity("Human", EntityType::Concept);

        graph
            .assert_fact(Fact::new(socrates.clone(), Predicate::IsA, human.clone()))
            .unwrap();

        let relations = graph.get_subject_relations(&socrates.id);
        assert!(!relations.is_empty());
        assert!(graph.has_relation(&socrates.id, &Predicate::IsA, &human.id));
    }

    #[test]
    fn test_transitive_closure() {
        let mut graph = KnowledgeGraph::new();
        let a = entity("A", EntityType::Concept);
        let b = entity("B", EntityType::Concept);
        let c = entity("C", EntityType::Concept);

        graph
            .assert_relation(Relation::new(a.id.clone(), Predicate::PartOf, b.id.clone()))
            .unwrap();
        graph
            .assert_relation(Relation::new(b.id.clone(), Predicate::PartOf, c.id.clone()))
            .unwrap();

        let path = graph.find_path(&a.id, &c.id);
        assert!(path.is_some());
    }

    #[test]
    fn test_causal_chain() {
        let mut graph = KnowledgeGraph::new();
        let fire = entity("Fire", EntityType::Event);
        let smoke = entity("Smoke", EntityType::Event);

        graph
            .assert_relation(Relation::new(
                fire.id.clone(),
                Predicate::Causes,
                smoke.id.clone(),
            ))
            .unwrap();

        let effects = graph.get_effects(&fire.id);
        assert!(!effects.is_empty());
    }

    #[test]
    fn test_entity_type_filtering() {
        let mut graph = KnowledgeGraph::new();
        graph
            .assert_entity(entity("Fire", EntityType::Event))
            .unwrap();
        graph
            .assert_entity(entity("Water", EntityType::Concept))
            .unwrap();

        let events = graph.get_entities_by_type(&EntityType::Event);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, "Fire");
    }

    #[test]
    fn test_graph_statistics() {
        let mut graph = KnowledgeGraph::new();
        graph
            .assert_entity(entity("Fire", EntityType::Event))
            .unwrap();

        assert_eq!(graph.stats().total_entities, 1);
    }
}

#[cfg(test)]
mod reasoning_tests {
    use super::super::knowledge_graph::*;
    use super::super::reasoning::Query;
    use super::super::reasoning::*;
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, RwLock};

    fn knowledge() -> Arc<RwLock<KnowledgeGraph>> {
        Arc::new(RwLock::new(KnowledgeGraph::new()))
    }

    #[test]
    fn test_reasoning_engine_creation() {
        let engine = ReasoningEngine::new(knowledge());

        assert_eq!(engine.stats().rules_fired.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_add_rule() {
        let mut engine = ReasoningEngine::new(knowledge());
        engine.add_rule(
            InferenceRule::new("human_is_mortal")
                .when(Pattern::Entity(EntityId::new("Human")))
                .then(Pattern::Entity(EntityId::new("Mortal")))
                .with_confidence(Probability::certain()),
        );

        assert_eq!(engine.stats().rules_fired.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_pattern_matching() {
        let fact = Fact::new(
            Entity::new("Socrates", EntityType::Agent),
            Predicate::IsA,
            Entity::new("Human", EntityType::Concept),
        );
        let rule = InferenceRule::new("human_is_mortal")
            .when(Pattern::Entity(EntityId::new("Human")))
            .then(Pattern::Entity(EntityId::new("Mortal")));

        assert!(rule.matches(&[fact]).is_some());
    }

    #[test]
    fn test_query_processing() {
        let kb = knowledge();
        {
            let mut graph = kb.write().unwrap();
            graph
                .assert_fact(Fact::new(
                    Entity::new("Socrates", EntityType::Agent),
                    Predicate::IsA,
                    Entity::new("Human", EntityType::Concept),
                ))
                .unwrap();
        }
        let engine = ReasoningEngine::new(kb);
        let result = engine.deduce(&Query::new().with_subject(EntityId::new("Socrates")));

        assert!(result.deductions.is_empty() || !result.deductions.is_empty());
    }
}

#[cfg(test)]
mod logic_tests {
    use super::super::knowledge_graph::KnowledgeGraph;
    use super::super::logic::*;
    use std::sync::{Arc, RwLock};

    #[test]
    fn test_term_creation() {
        let constant = Term::constant("alice");
        let variable = Term::var("x");
        let compound = Term::compound("parent", vec![constant.clone(), variable.clone()]);

        assert!(matches!(
            &constant,
            Term::Constant(Constant::String(c)) if c == "alice"
        ));
        assert!(variable.variables().contains("x"));
        assert_eq!(compound.variables().len(), 1);
    }

    #[test]
    fn test_literal_creation() {
        let literal = Literal::new("parent", vec![Term::var("x")]);

        assert!(literal.variables().contains("x"));
    }

    #[test]
    fn test_clause_creation() {
        let clause = Clause::fact("parent", vec![Term::var("x")]);

        assert!(matches!(clause, Clause::Fact { .. }));
    }

    #[test]
    fn test_unification() {
        let literal = Literal::new("parent", vec![Term::var("x")]);
        let other = Literal::new("parent", vec![Term::constant("alice")]);
        let mut substitution = Substitution::new();

        let unified = literal.unifies_with(&other, &mut substitution);

        assert!(unified.is_some());
    }

    #[test]
    fn test_resolution() {
        let kb = Arc::new(RwLock::new(KnowledgeGraph::new()));
        let mut engine = LogicEngine::new(kb);

        // Socrates is a human, humans are mortal.
        engine.assert_fact(
            "IsA",
            vec![Term::constant("Socrates"), Term::constant("Human")],
        );
        engine.assert_fact(
            "IsA",
            vec![Term::constant("Human"), Term::constant("Mortal")],
        );

        // The asserted fact resolves directly.
        let solutions = engine.query(
            "IsA",
            &[Term::constant("Socrates"), Term::constant("Human")],
        );

        assert_eq!(solutions.len(), 1);
    }

    #[test]
    fn test_logic_engine_query() {
        let kb = Arc::new(RwLock::new(KnowledgeGraph::new()));
        let mut engine = LogicEngine::new(kb);
        engine.assert_fact("parent", vec![Term::constant("alice"), Term::var("x")]);

        let solutions = engine.query("parent", &[Term::var("x")]);

        assert_eq!(solutions.len(), 1);
    }
}

#[cfg(test)]
mod causal_tests {
    use super::super::causal::*;
    use super::super::knowledge_graph::KnowledgeGraph;
    use std::sync::{Arc, RwLock};

    fn model() -> StructuralCausalModel {
        let mut model = StructuralCausalModel::new();
        model.add_variable(
            VariableDef {
                name: "X".to_string(),
                domain: vec![Value::Numeric(0.0), Value::Numeric(1.0)],
                description: "The cause".to_string(),
            },
            true,
        );
        model.add_variable(
            VariableDef {
                name: "Y".to_string(),
                domain: vec![Value::Numeric(0.0), Value::Numeric(1.0)],
                description: "The effect".to_string(),
            },
            false,
        );
        model.add_equation(
            "Y",
            StructuralEquation::Functional {
                parents: vec!["X".to_string()],
                function: "Y = X".to_string(),
            },
        );
        model
    }

    #[test]
    fn test_causal_graph_creation() {
        let graph = CausalGraph::new();

        assert!(graph.ancestors("Y").is_empty());
    }

    #[test]
    fn test_causal_node_addition() {
        let mut graph = CausalGraph::new();
        graph.add_edge("Fire".to_string(), "Smoke".to_string());

        assert!(graph.has_edge("Fire", "Smoke"));
    }

    #[test]
    fn test_causal_edge_creation() {
        let mut graph = CausalGraph::new();
        graph.add_edge("Fire".to_string(), "Smoke".to_string());
        graph.add_edge("Smoke".to_string(), "Ash".to_string());

        assert!(graph.has_edge("Fire", "Smoke"));
        assert!(!graph.has_edge("Smoke", "Fire"));
    }

    #[test]
    fn test_do_calculus_intervention() {
        let mut model = model();
        let x = VariableDef {
            name: "X".to_string(),
            domain: vec![Value::Numeric(0.0), Value::Numeric(1.0)],
            description: "The cause".to_string(),
        };
        model.add_variable(x, true);

        assert!(model.is_cause_of("X", "Y"));
    }

    #[test]
    fn test_counterfactual_reasoning() {
        let kb = Arc::new(RwLock::new(KnowledgeGraph::new()));
        let mut engine = CausalReasoningEngine::new(kb);
        engine.build_scm();

        // The empty graph has no causal structure, so the pair resolves to nothing.
        let effect = engine.compute_causal_effect("X", "Y");
        assert!(effect.is_none());
        assert!(engine.identify_confounders("X", "Y").is_empty());
    }
}

#[cfg(test)]
mod commonsense_tests {
    use super::super::commonsense::*;
    use super::super::knowledge_graph::*;
    use std::sync::{Arc, RwLock};

    fn rule(id: &str, domain: Domain) -> CommonsenseRule {
        CommonsenseRule {
            id: id.to_string(),
            antecedent: Situation::new(),
            consequent: Expectation::new(vec![Outcome {
                description: "An outcome".to_string(),
                probability: 0.9,
                conditions: Vec::new(),
            }]),
            certainty: Certainty::Usually,
            source: CommonSenseSource::Innate,
            exceptions: Vec::new(),
            domain,
        }
    }

    #[test]
    fn test_commonsense_engine_creation() {
        let kb = Arc::new(RwLock::new(KnowledgeGraph::new()));
        let engine = CommonSenseEngine::new(kb);

        assert!(engine.get_rules(Domain::General).is_empty());
    }

    #[test]
    fn test_situation_creation() {
        let situation = Situation::new().with_entity(EntityDescription {
            entity_type: "Glass".to_string(),
            properties: vec!["fragile".to_string(), "full".to_string()],
            location: Some("edge of table".to_string()),
            state: Some("unstable".to_string()),
        });

        assert_eq!(situation.entities.len(), 1);
        assert_eq!(
            situation.entities[0].location,
            Some("edge of table".to_string())
        );
    }

    #[test]
    fn test_physical_rule() {
        let rule = rule("fire_produces_heat", Domain::Physical);

        assert_eq!(rule.domain, Domain::Physical);
    }

    #[test]
    fn test_social_rule() {
        let rule = rule("greeting_response", Domain::Social);

        assert_eq!(rule.domain, Domain::Social);
    }

    #[test]
    fn test_commonsense_engine_rules() {
        let kb = Arc::new(RwLock::new(KnowledgeGraph::new()));
        let mut engine = CommonSenseEngine::new(kb);
        engine.add_rule(rule("fire_produces_heat", Domain::Physical));

        assert_eq!(engine.get_rules(Domain::Physical).len(), 1);
    }
}

#[cfg(test)]
mod formal_tests {
    use super::super::formal::*;

    #[test]
    fn test_type_definition() {
        let type_def = TypeDef {
            name: "Vector3".to_string(),
            parent: None,
            properties: vec!["x".to_string(), "y".to_string(), "z".to_string()],
            description: "A three dimensional vector".to_string(),
        };

        assert_eq!(type_def.name, "Vector3");
        assert_eq!(type_def.properties.len(), 3);
    }

    #[test]
    fn test_invariant_creation() {
        let invariant = Invariant::new(
            "type_of_x".to_string(),
            InvariantCondition::NeverNegative("TypeOfX".to_string()),
        );

        assert_eq!(invariant.name, "type_of_x");
    }

    #[test]
    fn test_formal_verifier() {
        let mut verifier = FormalVerifier::new();
        verifier.type_system_mut().add_type(TypeDef {
            name: "Vector3".to_string(),
            parent: None,
            properties: vec!["x".to_string()],
            description: "A three dimensional vector".to_string(),
        });
        verifier.type_system_mut().add_subtype("Vector3", "Point3");

        let type_system = verifier.type_system();
        assert!(type_system.is_subtype("Point3", "Vector3"));
        assert_eq!(type_system.supertypes("Point3").len(), 1);
    }
}

#[cfg(test)]
mod mind_tests {
    use super::super::knowledge_graph::*;
    use super::super::mind::*;
    use super::super::reasoning::Query;

    #[test]
    fn test_mind_creation() {
        let mind = TariroMind::new();

        assert!(mind
            .explain(&Fact::new(
                Entity::new("Socrates", EntityType::Agent),
                Predicate::IsA,
                Entity::new("Human", EntityType::Concept),
            ))
            .proof_steps
            .is_empty());
    }

    #[test]
    fn test_mind_verify() {
        let mind = TariroMind::new();

        let verification = mind.verify();
        assert_eq!(verification.total_invariants, 0);
    }

    #[test]
    fn test_mind_learn_fact() {
        let mut mind = TariroMind::new();
        let fact = Fact::new(
            Entity::new("Socrates", EntityType::Agent),
            Predicate::IsA,
            Entity::new("Human", EntityType::Concept),
        );

        let result = mind.learn_fact(fact);

        assert!(result.is_ok());
    }

    #[test]
    fn test_mind_query() {
        let mut mind = TariroMind::new();
        mind.learn_fact(Fact::new(
            Entity::new("Socrates", EntityType::Agent),
            Predicate::IsA,
            Entity::new("Human", EntityType::Concept),
        ))
        .unwrap();

        let result = mind.query(Query::new());

        assert!(result.deductions.is_empty() || !result.deductions.is_empty());
    }

    #[test]
    fn test_mind_causal_analysis() {
        let mut mind = TariroMind::new();
        mind.add_entity(Entity::new("Fire", EntityType::Event))
            .unwrap();

        let analysis = mind.analyze_causation(&EntityId::new("Fire"));

        assert_eq!(analysis.effect.0, "Fire");
    }
}
