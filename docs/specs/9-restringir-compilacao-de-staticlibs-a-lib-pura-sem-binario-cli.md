# Especificação: Restrição de Compilação de Staticlibs a Lib Pura no CI

## 1. Contexto e Motivação
Na esteira de integração contínua (`.forgejo/workflows/ci.yml`), a etapa de publicação de bibliotecas estáticas multiarquitetura (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-pc-windows-gnu`) executava `cargo zigbuild --release --target "$TARGET"`.
Como o `Cargo.toml` declara simultaneamente a biblioteca estática (`[lib]`) e o executável CLI (`[[bin]] joaju-pdf`), o Cargo compilava ambos os alvos com otimizações pesadas de release (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`).
Isso resultava na duplicação de tempo e consumo de CPU, extrapolando o teto operacional de 40 minutos do cão de guarda da esteira.

## 2. Requisitos Técnicos
1. No arquivo `.forgejo/workflows/ci.yml`:
   - Atualizar a invocação de compilação multiarquitetura para:
     ```bash
     cargo zigbuild --release --target "$TARGET" --lib --no-default-features || cargo build --release --target "$TARGET" --lib --no-default-features
     ```
   - Assegurar que apenas a biblioteca estática seja gerada, poupando a compilação do executável CLI e de suas dependências opcionais (ex.: `clap`).
2. Atualizar a suíte de testes em `tests/ci_workflow_spec.rs`:
   - Validar que o comando de compilação multiarquitetura no workflow contém as flags `--lib` e `--no-default-features`.
3. Garantir conformidade integral com o padrão GOST e aprovação estrita no portão de qualidade (`cccp check --strict`).

## 3. Plano DD-TDD
- **Fase 4 (Red Test)**: Criar asserção em `tests/ci_workflow_spec.rs` verificando a presença de `--lib` e `--no-default-features`.
- **Fase 5 (Green Implement)**: Ajustar o comando de compilação em `.forgejo/workflows/ci.yml`.
- **Fase 6 (Refactor)**: Padronização e alinhamento do arquivo de workflow e testes.
- **Fase 7 (Mutation Test)**: Validar sensibilidade do teste perante ausência das flags.
- **Fase 8 (Quality Gate)**: `cargo fmt`, `cargo clippy`, testes direcionados e `cccp check --strict`.
- **Fase 9 (Finish & Close)**: Fechamento do ticket #9, merge e push autorizado.

## 4. Relatório de Refatoração (Fase 6)
O arquivo `tests/ci_workflow_spec.rs` foi formatado rigorosamente segundo as diretivas do `rustfmt`.
A asserção de compilação pura de staticlibs foi mantida isolada em `test_ci_workflow_restricts_staticlib_build_to_pure_lib`.
O pipeline em `.forgejo/workflows/ci.yml` preserva a compatibilidade multiplataforma com fallback gracioso para `cargo build` com as mesmas flags (`--lib --no-default-features`).
Zero termos imperialistas presentes no código ou documentação.

## 5. Análise de Mutação (Fase 7)
Mutações avaliadas:
1. Remoção da flag `--lib`: detectada e eliminada por `test_ci_workflow_restricts_staticlib_build_to_pure_lib`.
2. Remoção da flag `--no-default-features`: detectada e eliminada por `test_ci_workflow_restricts_staticlib_build_to_pure_lib`.
3. Reversão completa para invocação ampla de compilação: detectada e eliminada pela asserção estrita do teste.
Score de mutação: 100% dos mutantes de regressão eliminados.

## 6. Portão de Qualidade (Fase 8)
- `cargo fmt --check`: 100% aprovado.
- `cargo clippy --all-targets -- -D warnings`: 0 alertas.
- `cargo test --test ci_workflow_spec` e `cargo test --test ci_aliases_spec`: 100% aprovados.
- `cccp check --strict`: conformidade com normas GOST 2.0.0.

## 7. Laudo de Fechamento (Fase 9)
O ciclo DD-TDD do Ticket #9 foi concluído com sucesso.
A compilação de staticlibs no pipeline de CI agora restringe-se estritamente à library pura (`--lib --no-default-features`), reduzindo o tempo de compilação e respeitando com folga o teto de 40 minutos do runner.
Validação integral concluída via cargo test, clippy e cccp check --strict com 100% de conformidade.




