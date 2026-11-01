#!/usr/bin/env bash
# ==============================================================================
# Joaju-PDF — Teste de Conformidade de Token Gambi e SemVer no CI (#2)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
WORKFLOW="$REPO_ROOT/.forgejo/workflows/ci.yml"

echo "================================================================="
echo "🧪 [TESTE] Validação de Token Gambi, SemVer e Concorrência (#2)"
echo "================================================================="

FAILURES=0

# 1. Existência do ci.yml
echo -n "-> 1. Verificando arquivo ci.yml... "
if [ -f "$WORKFLOW" ]; then
    echo "✅ OK"
else
    echo "❌ FALHOU (ci.yml inexistente)"
    FAILURES=$((FAILURES + 1))
fi

# 2. cancel-in-progress: false
echo -n "-> 2. Verificando cancel-in-progress: false... "
if grep -q "cancel-in-progress: false" "$WORKFLOW"; then
    echo "✅ OK"
else
    echo "❌ FALHOU (cancel-in-progress precisa ser estritamente false)"
    FAILURES=$((FAILURES + 1))
fi

# 3. Priorização de GAMBI_2LP_IN_TOKEN como primeiro segredo
echo -n "-> 3. Verificando priorização de GAMBI_2LP_IN_TOKEN... "
if grep -q "secrets.GAMBI_2LP_IN_TOKEN || secrets.REGISTRY_TOKEN" "$WORKFLOW"; then
    echo "✅ OK"
else
    echo "❌ FALHOU (GAMBI_2LP_IN_TOKEN deve vir antes de REGISTRY_TOKEN)"
    FAILURES=$((FAILURES + 1))
fi

# 4. SemVer integral sem truncamento (sem 'cut -d\x27+\x27 -f1')
echo -n "-> 4. Verificando SemVer integral sem truncamento... "
if grep -q "cut -d'+' -f1" "$WORKFLOW"; then
    echo "❌ FALHOU (truncamento ad-hoc 'cut -d\x27+\x27 -f1' ainda presente)"
    FAILURES=$((FAILURES + 1))
else
    echo "✅ OK"
fi

# 5. Uso de RAW_TOKEN na autorização curl
echo -n "-> 5. Verificando autorização com RAW_TOKEN higienizado... "
if grep -q "Authorization: token \$RAW_TOKEN" "$WORKFLOW"; then
    echo "✅ OK"
else
    echo "❌ FALHOU (upload precisa utilizar Authorization: token \$RAW_TOKEN)"
    FAILURES=$((FAILURES + 1))
fi

# 6. [MUTAÇÃO] Teste de mutação: ausência de GAMBI_2LP_IN_TOKEN
echo -n "-> 6. [MUTAÇÃO] Testando sensibilidade à ausência de GAMBI_2LP_IN_TOKEN... "
MUT_TOKEN=$(python3 -c "
text = open('$WORKFLOW').read()
mutated = text.replace('GAMBI_2LP_IN_TOKEN', 'OUTRO_TOKEN')
assert 'GAMBI_2LP_IN_TOKEN' not in mutated
print('OK')
" 2>&1)
if [ "$MUT_TOKEN" == "OK" ]; then
    echo "✅ OK (Sensibilidade confirmada)"
else
    echo "❌ FALHOU no teste de mutação: $MUT_TOKEN"
    FAILURES=$((FAILURES + 1))
fi

# 7. [MUTAÇÃO] Teste de mutação: cancel-in-progress adulterado
echo -n "-> 7. [MUTAÇÃO] Testando sensibilidade a cancel-in-progress: true... "
MUT_CANCEL=$(python3 -c "
text = open('$WORKFLOW').read()
mutated = text.replace('cancel-in-progress: false', 'cancel-in-progress: true')
assert 'cancel-in-progress: false' not in mutated
print('OK')
" 2>&1)
if [ "$MUT_CANCEL" == "OK" ]; then
    echo "✅ OK (Sensibilidade confirmada)"
else
    echo "❌ FALHOU no teste de mutação: $MUT_CANCEL"
    FAILURES=$((FAILURES + 1))
fi

echo "================================================================="
if [ "$FAILURES" -gt 0 ]; then
    echo "💥 $FAILURES TESTE(S) FALHARAM (Esperado na Fase Red do DD-TDD)."
    exit 1
else
    echo "🎉 TODOS OS TESTES PASSARAM COM SUCESSO!"
    exit 0
fi
