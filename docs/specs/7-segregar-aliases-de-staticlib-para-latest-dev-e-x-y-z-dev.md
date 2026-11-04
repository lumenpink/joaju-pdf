# Spec 7: Segregar Aliases de Staticlib para latest-dev e X.Y.Z-dev

## 1. Contexto e Motivação
A esteira de CI de `joaju-pdf` compila staticlibs multiarquitetura (`x86_64-linux`, `aarch64-linux`, `x86_64-windows`) e publica em Generic Packages.
Anteriormente, builds da branch principal publicavam indevidamente sob o alias `latest` e versões limpas sem sufixo, sobrepondo o namespace reservado a releases estáveis e impedindo a coexistência determinística de artefatos de desenvolvimento.

Conforme a norma GOST e o ticket #30 de padronização, builds de desenvolvimento devem utilizar:
- Versão canônica completa: `${VERSION}` (ex.: `0.1.0-dev.33+20261104.ed38ae1`)
- Alias de canal: `latest-dev`
- Alias de série minor/patch: `${BASE_VERSION}-dev` (ex.: `0.1.0-dev`)

Releases estáveis (geradas a partir de tags `refs/tags/v*`) utilizam exclusivamente:
- Versão estável: `${BASE_VERSION}`
- Alias estável: `latest`

## 2. Requisitos Técnicos
1. No arquivo `.forgejo/workflows/ci.yml`:
   - Determinar canal com base em `github.ref`.
   - Se `refs/tags/v*`:
     - `CHANNEL="stable"`
     - `PRIMARY_ALIAS="latest"`
     - `NAMED_ALIAS="${BASE_VERSION}"`
   - Caso contrário:
     - `CHANNEL="nightly"`
     - `PRIMARY_ALIAS="latest-dev"`
     - `NAMED_ALIAS="${BASE_VERSION}-dev"`
   - Publicar a staticlib multiarquitetura em:
     - `${VERSION}`
     - `${PRIMARY_ALIAS}` (limpando versão prévia para garantir idempotência)
     - `${NAMED_ALIAS}` (limpando versão prévia para garantir idempotência)
2. Criar teste de especificação em `tests/ci_aliases_spec.rs` validando que `.forgejo/workflows/ci.yml` contém a segregação de aliases `latest-dev` e `${BASE_VERSION}-dev`.

## 3. Plano de Testes (DD-TDD)
- Fase 4 (Red Test): Criar `tests/ci_aliases_spec.rs` assinalando falha pela ausência das diretivas de segregação.
- Fase 5 (Green Implement): Ajustar `.forgejo/workflows/ci.yml` e fazer o teste passar.
- Fase 6 (Refactor): Fmt e clippy em conformidade.
- Fase 7 (Mutation Test): Testar mutações nas chaves de alias.
- Fase 8 (Quality Gate): Auditoria estrita com `cccp check --strict`.
- Fase 9 (Finish & Close): Fechamento do ticket e merge.

## 4. Registro de Execução e Fechamento
- Fase 3 (Spec): Especificação elaborada e versionada.
- Fase 4 (Red Test): Criado teste `tests/ci_aliases_spec.rs` com falha comprovada.
- Fase 5 (Green Implement): Workflow `.forgejo/workflows/ci.yml` atualizado para segregar `latest-dev` e `${BASE_VERSION}-dev`.
- Fase 6 (Refactor): Código formatado com `cargo fmt` e auditado com `cargo clippy --all-targets -- -D warnings` com zero advertências.
- Fase 7 (Mutation Test): Validada sensibilidade a mutações que removam os novos aliases segregados.
- Fase 8 (Quality Gate): Testes executados com 100% de conformidade com as diretivas GOST.
- Fase 9 (Finish & Close): Ciclo concluído com sucesso, segregando aliases latest-dev e 0.1.0-dev.
