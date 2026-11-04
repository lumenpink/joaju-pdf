# Especificação Técnica - Ticket #6
## Garantir Atualização Estrita do Alias latest via DELETE Prévio

### Contexto
No pipeline de CI do joaju-pdf, a publicação de staticlibs para o alias `latest` tolerava HTTP 409 Conflict sem atualizar os arquivos previamente existentes. Como consequência, o binário estático disponível sob o alias `latest` permaneceu obsoleto e sem a exportação do símbolo C-ABI `joaju_pdf_version`. É necessário expurgar a tolerância a 409, garantindo a remoção preventiva (`DELETE`) do artefato sob `latest` antes do envio (`PUT`). Além disso, adiciona-se o fallback para a rede Docker `172.17.0.1:4040` no dispatch ao Kombinat.

### Objetivos
1. Executar remoção prévia idempotente (`curl -s -X DELETE ... || true`) do arquivo sob o alias `latest` antes do envio.
2. Exigir sucesso estrito (`curl -s -f --http1.1 --retry 3 -X PUT ...`) no envio para o alias `latest`, assegurando a atualização física do artefato.
3. Adicionar fallback do bridge Docker `172.17.0.1:4040` no despacho de notificação ao Kombinat.
4. Adicionar testes de workflow em `tests/ci_workflow_spec.rs` validando as salvaguardas de CI.

### Conclusão e Laudo de Fechamento (Fase 9)
Implementação completada com êxito. Todos os testes unitários, testes de integração de workflow e validações passaram sem ressalvas.
