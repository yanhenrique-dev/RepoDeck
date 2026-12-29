# Arquitetura (guia rápido) — RepoDeck

> Diagnóstico histórico, fontes e plano: [`archive/ARQUITETURA-RECOMENDADA.md`](archive/ARQUITETURA-RECOMENDADA.md).
> Contrato de dados: [`CONTRACT.md`](CONTRACT.md).
> Sistema de design: [`STYLEGUIDE.md`](STYLEGUIDE.md).

## v2 atual — workspace Rust (app GPUI + servidor Axum)

A partir da v2.0.0 o produto oficial é o workspace Rust; o legado Python/JS
abaixo continua em `master` congelado para paridade/rollback (branch
`release/v1.x`) e o dual-run prova a compatibilidade.

```
repodeck-domain        modelos, validação (URL/branch/nome/backups), erros HTTP
      ↑
repodeck-application   casos de uso (scan/check/update/rollback/map/flags/token),
                       portas, ProgressBus/LogBus
      ↑
repodeck-adapters      FS/scanner/zipmeta, settings(.env atômico), state
                       (atômico/quarentena/migração), locks fs2 entre processos,
                       GitHub client, updater ZIP/journal/backup/rollback
      ↑
repodeck-server        API HTTP v1 em Axum, auth local/remota, CSRF/Origem,
                       headers de segurança, assets estáticos
repodeck-desktop       app GPUI Kit = 1.1.0 (binário repodeck):
                       main.rs   wiring/estado/ações/render das views
                       theme.rs  paleta/tokens do STYLEGUIDE
                       components.rs helpers visuais puros
                       table.rs  delegate da DataTable
                       model.rs  view-model puro + snapshot da Biblioteca
                       progress.rs coalescing de progresso (~10 Hz)
                       prefs.rs  preferências XDG; window.rs titlebar/bounds
repodeck-platform      instância única (lock privado O_NOFOLLOW) e bandeja SNI
```

Regras da v2: `#![forbid(unsafe_code)]` em todos os crates; sem banco de dados;
estado em disco é o mesmo da v1 (`repos.json`, `.ghreposync/state.json`,
`config.json`, backups `.bak-*`, journals); `repodeck-desktop` não acessa rede
diretamente — fala com `AppService`/adapters; o render lê um snapshot cacheado
da Biblioteca (`LibrarySnapshot`), e eventos de progresso do download são
coalescidos no desktop (~10 Hz) preservando o estado final.

> Estado conhecido da v2.2 (em organização): `repodeck-server` ainda resolve
> `static/` relativo ao CWD; o legado Python/JS permanece em `master`; itens de
> segurança/dívida estão em `docs/REVIEW-2026-12-25.md` e issues do GitHub.

## Legado — backend Python (v1.0.1, congelado em `master` / `release/v1.x`)

A seção abaixo descreve o backend Python/FastAPI que originou o contrato v1.

## Decisão

**Monolito modular, camadas finas, contrato Pydantic como única "porta" real.**
Sem Clean/Hexagonal completo, sem ES modules, sem big-bang. O app é local,
monousuário, sem banco — a arquitetura serve para facilitar mudança, não para
implementar dogmas.

## Regra da dependência

```
domain (stdlib)  ←  application (ports)  ←  infrastructure (adapters)
                          ↑
                    interface (HTTP/Pydantic)
```

`infrastructure` só é citada no composition root (`app.py`). Exceção consciente:
os casos de uso retornam os modelos de `core/contract.py` para não criar DTOs
espelhados — registrar sempre que essa exceção for estendida.

## Backend — camadas já implementadas

```
app.py                       composition root + rotas finas + única tradução de erro
core/ports.py                Protocol: RepoStore, Remote, ArtifactStore, Discovery
core/application/
  deps.py                    AppDeps — implementa as 4 portas (callables injetados)
  errors.py                  DomainError com `status` (HTTP traduz, domínio não sabe)
  check.py                   check_all() — saiu de api_check
  update.py                  update_artifact() — saiu de api_update
core/locks.py                prune_registry() — evicção compartilhada dos 3 locks
core/updater.py              StateStore (porta) + _ModuleStateStore (adaptador padrão)
core/{scanner,zipmeta,state,github,settings,contract,sni,locks}.py  inalterados
```

`update_one`, `replace_zip_file`, `update_zip_only` e `rollback_one` aceitam
`store=` opcional. O padrão delega aos globais de `updater` (`upd.save_state`),
preservando os testes antigos; `tests/test_updater_store.py` prova a injeção.

`_deps()` em `app.py` lê os globais do módulo **no momento da chamada**, então os
testes antigos (`monkeypatch.setattr(appmod, "fetch_remote", ...)` etc.) continuam
funcionando. Os novos testes em `tests/test_application.py` chamam os casos de uso
diretamente, sem FastAPI, injetando fakes via `AppDeps`.

`_raise_http()` é o único lugar que converte `DomainError`/`ValueError` em
`HTTPException` — a camada de aplicação não importa FastAPI.

## Ordem dos locks (não reordenar)

1. `_update_lock(name)` — asyncio, no HTTP (`app.py`)
2. `_lock_for(name)` — RLock, no updater
3. `state_lock(base)` — RLock, no state

Locks são **por processo**: `uvicorn --workers>1` quebra a serialização. Se isso
ocorrer, migrar para lock de arquivo (`filelock >= 3.20.1`, CVE-2025-68146).

## Fronteiras que não podem mudar sem o rito

- `core/contract.py` é a autoridade. Nunca reger `static/contract/openapi.json` à mão.
- As funções `function` de topo dos scripts clássicos são acessadas pelo `vm` dos
  testes de frontend. Nunca convertê-las em `const` arrow, IIFE ou módulo ES.
- Literais de markup (ordem dos atributos, ids, `data-*`) são contrato dos testes
  e do CSS. `data-url-input` vem **antes** de `aria-label`.
- `theme.js` é externo e bloqueante no `<head>` por causa do CSP `script-src 'self'`.

## Camadas do `app.js` (banners no arquivo)

| Camada | Conteúdo | Pode tocar DOM? |
|---|---|---|
| A | `classifyRow`, `statusInfo`, `computeCounts`, `visibleRows`, `queueRows`, formatação | não |
| B | construtores de HTML + `computeViewModel` | não |
| C | `ApiError`, `api`, `settleByRecheck`, `doScan/doCheck/doUpdate/...` | via callbacks |
| D | `dom`, toast, foco/drafts, observers, `render()` | sim |
| E | roteador hash, `ACTIONS`, confirmações | sim |

`renderUnsafe()` = captura foco/drafts → `computeViewModel()` → `applyViewModel()`.

### Split físico (estágio 7)

Três scripts clássicos, todos `defer`, carregados nesta ordem no `index.html`
**e** no `load-app.mjs` (o realm é compartilhado; `function` de topo continua
sendo propriedade do sandbox, `const` fica no escopo lexical):

1. `static/core.js` (A) — formatação, `classifyRow`, `computeCounts`, seleção.
2. `static/api.js` (C) — `ApiError`, `api`, `settleByRecheck`.
3. `static/app.js` (B + D + E) — construtores de HTML, adaptador DOM, rotas e `init()`.

`theme.js` continua primeiro e síncrono no `<head>` (CSP). `consumer-fields.mjs`
lê os três arquivos — a ordem de carga é contrato, não detalhe.

## Progresso de download

`core/progress.py` mantém um registry **volátil** por repo (`start/update/finish/fail/clear`).
`download_zip` reporta chunks via `progress_name=name`, repassado por `update_one` e
`update_zip_only`. `GET /api/progress` (`ProgressResponse`) devolve o download ativo
mais recente com `percent`; o front faz polling de 250 ms só enquanto `state.busy`,
troca a barra para `data-state="determinate"` e mostra "Baixando X de Y".
Nada é persistido — é estado de UI, não de domínio.

## Gate (toda mudança)

```bash
.venv/bin/python -m pytest tests/ -q
node --test tests/js/*.test.mjs
node tests/js/consumer-fields.mjs
for f in static/core.js static/api.js static/app.js static/theme.js; do node --check "$f"; done
.venv/bin/ruff check app.py core tray.py tests/
.venv/bin/pyright --pythonpath .venv/bin/python app.py core tray.py
```
