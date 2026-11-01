# Spec: Ticket #1 - Suportar Fontes .typ Virtuais e Perfil Lilya

## 1. Contexto e Motivação
O motor `joaju-pdf` fornece a camada de compilação Typst via C-ABI FFI para consumo estático pelo `joaju`.
Para compilar documentos complexos que importam templates locais (como `trabalho-ufsc.typ`), o resolver de assets precisa identificar arquivos terminados em `.typ` e injetá-los como fontes de texto no `TypstEngine` (`with_static_source_file_resolver`), além de registrar assets binários (`with_static_asset_resolver`).
Adicionalmente, alinha-se a especificação GOST com o perfil `lilya` e workflow `ci.yml`.

## 2. Requisitos Técnicos
- **Injeção de Fontes Typst Virtuais**: `compile_typst_to_pdf_with_assets` deve detectar assets com extensão `.typ` e registrá-los como fontes adicionais no motor Typst.
- **Conformidade GOST Lilya**: Migração para perfil `https://lilya.2lp.in/profile.md` e conformidade estrita com `cccp check --strict`.
- **Compilação Estática**: `+crt-static`, zero símbolos dinâmicos da glibc.

## 3. Critérios de Aceitação
- Testes unitários/integração validando compilação de documento typst com template importado.
- `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem avisos ou erros.
- `cccp check --strict` aprovado com 100%.


## 4. Conclusão da Fase 9
- Suporte a `.typ` virtuais validado via `tests/resolver_spec.rs`.
- Perfil Lilya sincronizado e auditado com 100% no `cccp check --strict`.
