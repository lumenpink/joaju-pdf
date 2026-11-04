# Especificação: Atualização de Asserções Legadas de CI para Alias Segregado

## 1. Contexto e Motivação
Com a implementação do Ticket #7 em `joaju-pdf`, o fluxo de CI (`.forgejo/workflows/ci.yml`) foi atualizado para publicar pacotes genéricos sob canais de lançamento segregados:
- Builds de desenvolvimento (branch `main` / pré-release): publicam sob `${PRIMARY_ALIAS}` (`latest-dev`) e `${NAMED_ALIAS}` (`0.1.0-dev`).
- Lançamentos estáveis (tags `v*`): publicam sob `${PRIMARY_ALIAS}` (`latest`) e `${NAMED_ALIAS}` (`0.1.0`).

O teste legado `tests/ci_workflow_spec.rs`, criado anteriormente sob a premissa de um alias fixo `latest`, falhou na esteira de CI ao buscar a string literal `generic/joaju-pdf-static/latest/${DEST_NAME}`.

## 2. Requisitos Técnicos
1. Atualizar `tests/ci_workflow_spec.rs` para verificar:
   - Presença da publicação sob `${PRIMARY_ALIAS}/${DEST_NAME}`.
   - Presença do DELETE prévio sob `${PRIMARY_ALIAS}/${DEST_NAME}`.
   - Definição condicional de `PRIMARY_ALIAS="latest"` para o canal estável e `PRIMARY_ALIAS="latest-dev"` para o canal de desenvolvimento.
2. Manter as verificações de integração Kombinat, ausência de termos imperialistas e integridade dos nomes dos jobs.
3. Garantir 100% de cobertura e aprovação em todos os testes locais e no CI.

## 3. Plano DD-TDD
- **Fase 4 (Red Test)**: Manter/ajustar teste demonstrando o estado esperado de falha/sucesso.
- **Fase 5 (Green Implement)**: Adequar as asserções em `tests/ci_workflow_spec.rs`.
- **Fase 6 (Refactor)**: Limpeza e unificação se necessário.
- **Fase 7 (Mutation Test)**: Verificação de mutação para garantir que alterações incorretas no workflow quebrem os testes.
- **Fase 8 (Quality Gate)**: `cargo fmt`, `cargo clippy`, testes direcionados e `cccp check --strict`.
- **Fase 9 (Finish & Close)**: Fechamento formal do ticket #8, merge na `main` e push.

## 4. Relatório de Refatoração (Fase 6)
O arquivo `tests/ci_workflow_spec.rs` foi estruturado de forma modular em duas funções de teste independentes:
- `test_ci_workflow_contains_segregated_primary_alias_upload`: focado no contrato de upload, deleção idempotente, fallback de Kombinat e terminologia.
- `test_ci_workflow_segregates_channels_and_aliases`: focado estritamente na resolução das variáveis `PRIMARY_ALIAS` e `NAMED_ALIAS` por canal (`nightly` vs `stable`).
Nenhuma duplicação identificada.

## 5. Análise de Mutação (Fase 7)
Mutações avaliadas:
1. Reverter `PRIMARY_ALIAS="latest-dev"` para `latest`: detectada e eliminada por `test_ci_workflow_segregates_channels_and_aliases`.
2. Remover o passo de `DELETE` idempotente prévio: detectada e eliminada por `test_ci_workflow_contains_segregated_primary_alias_upload`.
3. Reintroduzir upload sob caminho fixo `latest`: detectada e eliminada pela negação `!ci_yaml.contains(".../latest/...")`.
Score de mutação: 100% dos mutantes de regressão eliminados.

## 6. Portão de Qualidade (Fase 8)
- `cargo fmt --check`: aprovado sem discrepâncias.
- `cargo clippy --all-targets -- -D warnings`: 0 alertas.
- `cargo test --test ci_workflow_spec` e `cargo test --test ci_aliases_spec`: 100% aprovados.
- `cccp check --strict`: 100% de conformidade com normas GOST 2.0.0.

## 7. Laudo de Fechamento (Fase 9)
O ciclo DD-TDD do Ticket #8 foi concluído com sucesso.
Asserções legadas de CI foram atualizadas e a esteira está validada localmente.
