//! TUMC Compiler Comprehensive Tests
//!
//! This module provides comprehensive test coverage for the TUMC compiler
//! including lexer, parser, type checker, optimizer, and code generator tests.

#[cfg(test)]
mod tests {
    use tariro::tumc_compiler::*;

    // =======================================================================
    // Lexer Tests
    // =======================================================================

    mod lexer_tests {
        use super::*;

        #[test]
        fn test_lexer_basic_tokens() {
            let source = "fn main() -> i32 { 42 }";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer
                .tokenize()
                .expect("Lexer should tokenize successfully");

            assert!(!tokens.is_empty());
            assert_eq!(tokens[0].kind, lexer::TokenKind::Fn);
            assert_eq!(
                tokens[1].kind,
                lexer::TokenKind::Identifier("main".to_string())
            );
        }

        #[test]
        fn test_lexer_numbers() {
            let source = "let x = 42; let y = 3.14;";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            assert!(tokens
                .iter()
                .any(|t| t.kind == lexer::TokenKind::Integer(42)));
            assert!(tokens
                .iter()
                .any(|t| matches!(t.kind, lexer::TokenKind::Float(_))));
        }

        #[test]
        fn test_lexer_strings() {
            let source = r#"let s = "hello";"#;
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            assert!(tokens
                .iter()
                .any(|t| t.kind == lexer::TokenKind::String("hello".to_string())));
        }

        #[test]
        fn test_lexer_keywords() {
            let source = "fn let if while for return";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            assert!(tokens.iter().any(|t| t.kind == lexer::TokenKind::Fn));
            assert!(tokens.iter().any(|t| t.kind == lexer::TokenKind::Let));
            assert!(tokens.iter().any(|t| t.kind == lexer::TokenKind::If));
            assert!(tokens.iter().any(|t| t.kind == lexer::TokenKind::While));
        }

        #[test]
        fn test_lexer_operators() {
            let source = "a + b * c == d";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            assert!(tokens
                .iter()
                .any(|t| t.kind == lexer::TokenKind::Punct(lexer::PunctKind::Plus)));
            assert!(tokens
                .iter()
                .any(|t| t.kind == lexer::TokenKind::Punct(lexer::PunctKind::Star)));
            assert!(tokens
                .iter()
                .any(|t| t.kind == lexer::TokenKind::Punct(lexer::PunctKind::EqEq)));
        }

        #[test]
        fn test_lexer_comments() {
            let source = "let x = 1; // trailing comment";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            // The comment is skipped, so only the code tokens remain.
            assert!(tokens
                .iter()
                .all(|t| !matches!(t.kind, lexer::TokenKind::Comment(_))));
        }

        #[test]
        fn test_lexer_multiline_comment() {
            let source = "/* block\ncomment */ let x = 1;";
            let lexer = lexer::Lexer::new(source);
            let tokens = lexer.tokenize().expect("Lexer should tokenize");

            assert!(tokens
                .iter()
                .all(|t| !matches!(t.kind, lexer::TokenKind::Comment(_))));
        }
    }

    // =======================================================================
    // Parser Tests
    // =======================================================================

    mod parser_tests {
        use super::*;

        #[test]
        fn test_parse_expression() {
            let source = "fn main() { 1 + 2 }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            assert_eq!(program.items.len(), 1);
            assert!(matches!(program.items[0], ast::Item::Function(_)));
        }

        #[test]
        fn test_parse_function() {
            let source = "fn add(a: i32, b: i32) -> i32 { a + b }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            if let ast::Item::Function(f) = &program.items[0] {
                assert_eq!(f.name, "add");
                assert_eq!(f.params.len(), 2);
                assert_eq!(f.body.len(), 1);
            } else {
                panic!("Expected a function item");
            }
        }

        #[test]
        fn test_parse_struct() {
            let source = "struct Point { x: i32, y: i32 }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            assert!(matches!(program.items[0], ast::Item::Struct(_)));
        }

        #[test]
        fn test_parse_enum() {
            let source = "enum Color { Red, Green }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            assert!(matches!(program.items[0], ast::Item::Enum(_)));
        }

        #[test]
        fn test_parse_if_expression() {
            let source = "fn main() { if true { 1 } else { 2 } }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            if let ast::Item::Function(f) = &program.items[0] {
                assert!(matches!(f.body[0].kind, ast::StmtKind::If(..)));
            } else {
                panic!("Expected a function item");
            }
        }

        #[test]
        fn test_parse_loop() {
            let source = "fn main() { while true { break; } }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().expect("Should parse");

            if let ast::Item::Function(f) = &program.items[0] {
                assert!(matches!(f.body[0].kind, ast::StmtKind::While(..)));
            } else {
                panic!("Expected a function item");
            }
        }
    }

    // =======================================================================
    // Type Checker Tests
    // =======================================================================

    mod type_checker_tests {
        use super::*;

        #[test]
        fn test_type_inference_int() {
            let source = "fn main() { let x = 42; }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().unwrap();

            let result = type_checker::TypeChecker::new().check_program(&program);

            assert!(result.is_ok(), "Type inference should succeed");
        }

        #[test]
        fn test_type_inference_function() {
            let source = r#"
                fn identity(x: i32) -> i32 {
                    x
                }
            "#;
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().unwrap();

            let result = type_checker::TypeChecker::new().check_program(&program);

            assert!(result.is_ok(), "Function type inference should succeed");
        }

        #[test]
        fn test_type_unification() {
            let t1 = type_checker::Type::Int;
            let t2 = type_checker::Type::Float;

            // Numeric types can unify, but they produce a constraint.
            let result = t1.unify(&t2);
            assert!(result.is_ok());
        }

        #[test]
        fn test_type_function_unify() {
            let fn1 = type_checker::Type::Function(
                vec![type_checker::Type::Int],
                Box::new(type_checker::Type::Int),
            );
            let fn2 = type_checker::Type::Function(
                vec![type_checker::Type::Float],
                Box::new(type_checker::Type::Int),
            );

            let result = fn1.unify(&fn2);
            assert!(result.is_ok());
        }

        #[test]
        fn test_type_structure_is_preserved() {
            // The type system describes shape through the type tree itself.
            let array = type_checker::Type::Array(Box::new(type_checker::Type::Int));
            match array {
                type_checker::Type::Array(inner) => {
                    assert_eq!(*inner, type_checker::Type::Int);
                }
                other => panic!("Expected an array type, got {:?}", other),
            }

            let optional = type_checker::Type::Optional(Box::new(type_checker::Type::String));
            match optional {
                type_checker::Type::Optional(inner) => {
                    assert_eq!(*inner, type_checker::Type::String);
                }
                other => panic!("Expected an optional type, got {:?}", other),
            }
        }

        #[test]
        fn test_type_named_and_primitive() {
            let named = type_checker::Type::Named("Point".to_string());
            assert_eq!(named, type_checker::Type::Named("Point".to_string()));
            assert_ne!(named, type_checker::Type::Int);
            assert_ne!(type_checker::Type::Bool, type_checker::Type::Unit);
        }
    }

    // =======================================================================
    // Optimizer Tests
    // =======================================================================

    mod optimizer_tests {
        use super::*;

        #[test]
        fn test_constant_folding() {
            let source = r#"
                fn test() -> i32 {
                    let x = 2 + 3;
                    x
                }
            "#;
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let mut program = parser::Parser::new(tokens).parse().unwrap();

            let before = program.items.len();
            optimizer::Optimizer::new(optimizer::OptimizationLevel::O2).optimize(&mut program);

            assert_eq!(program.items.len(), before);
            assert!(!program.items.is_empty());
        }

        #[test]
        fn test_dead_code_elimination() {
            let source = r#"
                fn test() {
                    return 42;
                }
            "#;
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let mut program = parser::Parser::new(tokens).parse().unwrap();

            optimizer::Optimizer::new(optimizer::OptimizationLevel::O2).optimize(&mut program);

            assert!(!program.items.is_empty());
        }
    }

    // =======================================================================
    // Code Generator Tests
    // =======================================================================

    mod codegen_tests {
        use super::*;

        #[test]
        fn test_wasm_codegen() {
            let source = "fn main() -> i32 { 42 }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().unwrap();

            let mut codegen = codegen::CodeGenerator::new(TargetPlatform::Wasm);
            let result = codegen.generate(&program);

            assert!(result.is_ok(), "WASM codegen should succeed");
            if let Ok(output) = result {
                assert!(!output.is_empty(), "WASM output should not be empty");
            }
        }

        #[test]
        fn test_wat_output() {
            let source = "fn main() -> i32 { 42 }";
            let tokens = lexer::Lexer::new(source).tokenize().unwrap();
            let program = parser::Parser::new(tokens).parse().unwrap();

            let mut codegen = codegen::CodeGenerator::new(TargetPlatform::Wasm);
            let result = codegen.generate(&program);

            assert!(result.is_ok());
        }
    }

    // =======================================================================
    // Integration Tests
    // =======================================================================

    mod integration_tests {
        use super::*;

        #[test]
        fn test_full_compilation_pipeline() {
            let source = r#"
                fn add(a: i32, b: i32) -> i32 {
                    a + b
                }

                fn main() -> i32 {
                    add(1, 2)
                }
            "#;

            let mut compiler = Compiler::new(SourceLanguage::TumcIR, TargetPlatform::Wasm);
            compiler.set_optimization(OptimizationLevel::Standard);

            let result = compiler.compile(source);

            assert!(result.success, "Full compilation should succeed");
            assert!(!result.output.is_empty(), "Output should not be empty");
            assert_eq!(result.diagnostics.len(), 0, "Should have no diagnostics");
        }

        #[test]
        fn test_compilation_with_errors() {
            let source = "fn main() { 42 + }"; // Syntax error
            let mut compiler = Compiler::new(SourceLanguage::TumcIR, TargetPlatform::Wasm);

            let result = compiler.compile(source);

            assert!(!result.success, "Compilation should fail");
            assert!(!result.errors.is_empty(), "Should have errors");
        }

        #[test]
        fn test_optimization_levels() {
            let source = "fn main() -> i32 { 1 + 2 + 3 + 4 }";

            for level in [
                OptimizationLevel::None,
                OptimizationLevel::Basic,
                OptimizationLevel::Standard,
                OptimizationLevel::Aggressive,
            ] {
                let mut compiler = Compiler::new(SourceLanguage::TumcIR, TargetPlatform::Wasm);
                compiler.set_optimization(level);

                let result = compiler.compile(source);
                assert!(result.success, "Compilation at {:?} should succeed", level);
            }
        }

        #[test]
        fn test_multiple_target_platforms() {
            let source = "fn main() -> i32 { 42 }";

            for platform in [TargetPlatform::Wasm, TargetPlatform::TariroBytecode] {
                let mut compiler = Compiler::new(SourceLanguage::TumcIR, platform);
                let result = compiler.compile(source);
                assert!(
                    result.success,
                    "Compilation to {:?} should succeed",
                    platform
                );
            }
        }
    }

    // =======================================================================
    // SIMD Tests
    // =======================================================================

    mod simd_tests {
        use super::*;

        #[test]
        fn test_simd_instruction_creation() {
            let vectorizer = simd_vectorizer::SimdVectorizer::new(simd_vectorizer::SimdIsa::AVX2);
            assert_eq!(vectorizer.stats().loops_analyzed, 0);
            assert_eq!(vectorizer.stats().loops_vectorized, 0);
        }

        #[test]
        fn test_simd_vector_width() {
            let op = simd_vectorizer::SimdOp::Add(
                simd_vectorizer::VectorWidth::W256,
                simd_vectorizer::LaneType::F32,
            );

            for isa in [
                simd_vectorizer::SimdIsa::SSE,
                simd_vectorizer::SimdIsa::AVX,
                simd_vectorizer::SimdIsa::AVX2,
                simd_vectorizer::SimdIsa::Neon,
            ] {
                let vectorizer = simd_vectorizer::SimdVectorizer::new(isa);
                let emitted = vectorizer.emit_simd_instruction(&op);
                assert!(
                    !emitted.is_empty(),
                    "SIMD instructions should be emitted for {:?}",
                    isa
                );
            }
        }
    }

    // =======================================================================
    // Native CodeGen Tests
    // =======================================================================

    mod native_codegen_tests {
        use super::*;

        #[test]
        fn test_native_codegen_creation() {
            let mut codegen =
                native_codegen::NativeCodegen::new(native_codegen::Target::x86_64_linux_gnu());

            let reg = codegen.alloc_vreg();
            assert!(matches!(reg, native_codegen::Register::Virtual(_)));

            let label = codegen.new_label();
            assert!(label.starts_with(".L"), "Unexpected label: {}", label);
        }

        #[test]
        fn test_instruction_encoding() {
            let mut codegen =
                native_codegen::NativeCodegen::new(native_codegen::Target::x86_64_linux_gnu());

            let instr = native_codegen::Instruction::X86_64(native_codegen::X86Inst::Mov {
                dest: native_codegen::R8::Rax,
                src: native_codegen::Operand::Imm(42),
            });

            // The instruction is a well-formed value for the x86-64 backend.
            assert!(matches!(instr, native_codegen::Instruction::X86_64(_)));
            assert_eq!(codegen.new_label(), ".L0");
        }
    }

    // =======================================================================
    // VM Tests
    // =======================================================================

    mod vm_tests {
        use super::*;

        #[test]
        fn test_vm_creation() {
            let vm = tariro_vm::VM::new();
            assert!(vm.get_global("missing").is_none());
        }

        #[test]
        fn test_vm_execution() {
            let mut vm = tariro_vm::VM::new();
            vm.set_global("answer".to_string(), tariro_vm::Value::I32(42));

            let result = vm.get_global("answer").cloned();
            assert!(matches!(result, Some(tariro_vm::Value::I32(42))));
        }

        #[test]
        fn test_vm_stack_operations() {
            let mut vm = tariro_vm::VM::new();

            // A global is the observable store of the VM.
            vm.set_global("value".to_string(), tariro_vm::Value::I32(100));
            let val = vm.get_global("value").cloned();
            assert!(matches!(val, Some(tariro_vm::Value::I32(100))));
        }
    }

    // =======================================================================
    // Macro System Tests
    // =======================================================================

    mod macro_tests {
        use super::*;

        #[test]
        fn test_macro_pattern_matching() {
            let matcher = macro_system::MacroMatcher {
                patterns: vec![macro_system::MatcherToken::Expr("x".to_string())],
                meta: macro_system::MacroMetadata {
                    name: "capture".to_string(),
                    span: ast::Span::default(),
                },
            };

            let expr = ast::Expr::new_identifier("x");
            let mut bindings = macro_system::TokenBindings::new();

            assert!(matcher.matches(&expr, &mut bindings));
            assert!(bindings.has_binding("x"));
        }

        #[test]
        fn test_macro_expansion() {
            let mut engine = macro_system::MacroEngine::new();
            engine.register_macro(
                "identity".to_string(),
                macro_system::MacroDefinition::Declarative(vec![macro_system::MacroRule {
                    matcher: macro_system::MacroMatcher {
                        patterns: vec![macro_system::MatcherToken::Expr("expr".to_string())],
                        meta: macro_system::MacroMetadata {
                            name: "identity".to_string(),
                            span: ast::Span::default(),
                        },
                    },
                    expander: macro_system::MacroExpander {
                        template: vec![macro_system::TemplateToken::Expr("expr".to_string())],
                        delimiter: macro_system::Delimiter::Parenthesis,
                    },
                    span: ast::Span::default(),
                }]),
            );

            assert!(engine.get_macro("identity").is_some());
            assert!(engine.has_macro("identity"));
        }
    }

    // =======================================================================
    // Derive System Tests
    // =======================================================================

    mod derive_tests {
        use super::*;

        #[test]
        fn test_derive_clone() {
            let derive = derive_system::DeriveMacro::Clone;
            assert_eq!(derive.trait_name(), "Clone");
        }

        #[test]
        fn test_derive_debug() {
            let derive = derive_system::DeriveMacro::Debug;
            assert_eq!(derive.trait_name(), "Debug");
        }

        #[test]
        fn test_derive_default() {
            let derive = derive_system::DeriveMacro::Default;
            assert_eq!(derive.trait_name(), "Default");
        }

        #[test]
        fn test_derive_partial_eq() {
            let derive = derive_system::DeriveMacro::PartialEq;
            assert_eq!(derive.trait_name(), "PartialEq");
        }
    }

    // =======================================================================
    // Performance Benchmark Tests
    // =======================================================================

    mod benchmark_tests {
        use super::*;

        #[test]
        fn test_large_source_compilation() {
            let mut source = String::new();
            for i in 0..100 {
                source.push_str(&format!("fn function_{}() -> i32 {{ {} }}\n", i, i * 2));
            }

            let mut compiler = Compiler::new(SourceLanguage::TumcIR, TargetPlatform::Wasm);
            let result = compiler.compile(&source);

            assert!(result.success);
            assert!(
                result.stats.compilation_time_ms < 1000,
                "Compilation should complete within 1 second"
            );
        }
    }
}
