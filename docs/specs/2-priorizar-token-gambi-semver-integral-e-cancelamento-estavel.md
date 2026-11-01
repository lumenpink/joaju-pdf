# Spec do Ticket #2: Priorizar Token Gambi, SemVer Integral e Cancelamento Estável

## 1. Contexto e Motivação
A nova versão do `cccp` padroniza e reescreve a versão canônica diretamente no `Cargo.toml` e `VERSION` em total conformidade com o SemVer 2.0.0. Portanto, não é necessário fazer qualquer truncamento ad-hoc (`cut -d'+' -f1`) ou uploads redundantes na esteira: a versão declarada em `VERSION` é única e canônica.

Além disso, a esteira CI do `joaju-pdf` precisa:
1. Desativar cancelamentos concorrentes automáticos em commits da `main` (`cancel-in-progress: false`), evitando que cancelamentos atribuam status falso de falha (`failure`) aos commits no Forgejo.
2. Priorizar estritamente o token `GAMBI_2LP_IN_TOKEN`, com fallback para `REGISTRY_TOKEN`, `GIT_2LP_TOKEN` e `FORGEJO_TOKEN`.
3. Higienizar a variável de token (`RAW_TOKEN="${TOKEN#Bearer }"`) antes do envio nos cabeçalhos de autenticação (`Authorization: token $RAW_TOKEN` e no `credentials.toml`).

## 2. Escopo Técnico
- `.forgejo/workflows/ci.yml`:
  - `concurrency.cancel-in-progress`: ajustar para `false`.
  - Priorizar `secrets.GAMBI_2LP_IN_TOKEN`.
  - Utilizar `VERSION=$(head -n 1 VERSION | tr -d ' \r\n')` diretamente, sem truncamento.
  - Utilizar `RAW_TOKEN` na autenticação de upload para `Generic Packages`.
- Testes:
  - Criar teste automatizado em `tests/test_ci_token_and_semver_conformance.sh` para verificar a configuração canônica do workflow.

## 3. Plano de Fases DD-TDD
- [x] Fase 1 (Ticket): #2 criado
- [x] Fase 2 (Branch): `fix/2-priorizar-token-gambi-semver-integral-e-cancelamento-estavel` ativada
- [x] Fase 3 (Spec): Especificação técnica elaborada
- [x] Fase 4 (Red Test): Teste automatizado falho para as novas exigências do workflow
- [x] Fase 5 (Green Implement): Atualização de `.forgejo/workflows/ci.yml`
- [x] Fase 6 (Refactor): Limpeza e clippy zero warnings
- [x] Fase 7 (Mutation/Adversarial): Testes mutantes de sensibilidade
- [x] Fase 8 (Quality Gate): Auditoria `cccp check --strict`, `cargo fmt --check` e `cargo clippy`
- [x] Fase 9 (Finish): Encerramento com `cccp close` e merge via `cccp merge`
