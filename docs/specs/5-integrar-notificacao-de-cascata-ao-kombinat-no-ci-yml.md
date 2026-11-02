# Spec 5: Integrar Notificação de Cascata ao Kombinat no ci.yml

## 1. Contexto e Motivação
Para manter o grafo de dependências do ecossistema `joaju` atualizado de forma contínua e determinística, a esteira do `joaju-pdf` deve notificar a API do daemon central `kombinat` (`POST http://127.0.0.1:4040/api/cascade/dispatch`) imediatamente após concluir a compilação e publicação dos binários de staticlib multiarch e da crate.

## 2. Requisitos Técnicos
- Adicionar step de notificação ao daemon Kombinat no workflow `.forgejo/workflows/ci.yml`.
- Validar via teste de integração `tests/ci_workflow_spec.rs` que o workflow contém o endpoint `http://127.0.0.1:4040/api/cascade/dispatch`.

## 3. Plano de Testes (DD-TDD)
- Fase 4 (Red Test): Adicionada asserção em `tests/ci_workflow_spec.rs` verificando presença do endpoint do Kombinat.
- Fase 5 (Green Implement): Atualizado `.forgejo/workflows/ci.yml` com chamada ao Kombinat.
- Fase 8: Testes verdes, clippy limpo, `cccp check --strict` com 100% de conformidade.

## 4. Status do Ciclo DD-TDD
- **Status:** Concluído com sucesso (Fases 1 a 9).
