<div align="center">
  <img src="docs/assets/orbital-banner.svg" alt="Orbital, terminal de análise de asteroides com a Terra em ciano e uma trajetória em vermelho" width="100%" />
  <h1>Orbital</h1>
  <p><strong>Monitoramento de asteroides e análise científica em Rust</strong></p>
  <p>
    <img src="https://img.shields.io/badge/Rust-Terminal-38BDF8?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Terminal em Rust" />
    <img src="https://img.shields.io/badge/PostgreSQL-Persist%C3%AAncia-22C55E?style=for-the-badge&amp;logo=postgresql&amp;logoColor=white" alt="Persistência em PostgreSQL" />
    <img src="https://img.shields.io/badge/React-Dashboard-A78BFA?style=for-the-badge&amp;logo=react&amp;logoColor=white" alt="Dashboard React" />
  </p>
  <p>
    <a href="#executar-localmente">Executar localmente</a> ·
    <a href="#atalhos-do-terminal">Atalhos</a> ·
    <a href="#api">API</a> ·
    <a href="#validação-científica">Validação científica</a>
  </p>
</div>

---

## O que o Orbital faz

O Orbital coleta previsões de aproximações de asteroides da NASA NeoWs e grava os eventos no PostgreSQL. O terminal e a API consultam essa base local. No terminal, as aproximações aparecem da mais recente para a mais antiga. Selecione um evento para inspecionar a data, a distância e a velocidade registradas. Com o JPL SBDB configurado, a tela também pode simular a órbita do objeto selecionado.

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>🛰️ Terminal</h3>
      <p>Busca por nome ou ID, navegação pelo teclado, seleção da aproximação e visualização orbital com a Terra em ciano e o alvo em vermelho.</p>
    </td>
    <td width="33%" valign="top">
      <h3>🗄️ Ingestão</h3>
      <p>Coleta em lotes de até sete datas inclusivas, UPSERT transacional e histórico de sincronização.</p>
    </td>
    <td width="33%" valign="top">
      <h3>📊 Análises</h3>
      <p>API e painel React com estatísticas descritivas, histogramas, séries temporais e correlação entre velocidade e distância.</p>
    </td>
  </tr>
</table>

## Tecnologias e ferramentas

<div align="center">
  <img src="https://skillicons.dev/icons?i=rust,postgres,docker,react,ts,html,css,js,git,github&amp;theme=dark" alt="Rust, PostgreSQL, Docker, React, TypeScript, HTML, CSS, JavaScript, Git e GitHub" />
  <p><strong>Ratatui</strong> · <strong>Crossterm</strong> · <strong>Axum</strong> · <strong>Tokio</strong> · <strong>SQLx</strong> · <strong>Vite</strong></p>
</div>

---

## Executar localmente

Instale Rust com Cargo e Docker com Compose. Para rodar também o painel web, instale Node.js com npm. Na raiz do repositório, copie `.env.example` para `.env`. Use `POSTGRES_PASSWORD` e `DATABASE_URL` com a mesma senha e configure `NASA_API_KEY` para coletar dados.

```powershell
Copy-Item .env.example .env
# Edite .env antes de continuar
docker compose up -d --wait
cargo run --bin synchronize -- 2026-12-01 2026-12-08
cargo run --bin orbital_terminal -- --color
```

O terminal abre nos sete dias de calendário que terminam na última data de aproximação armazenada. Para consultar um período fixo, passe as duas datas após `--`. Para usar o JPL SBDB, configure `ORBITAL_JPL_CONTACT` com um e-mail ou URL de contato.

### Atalhos do terminal

| Tecla | Ação |
| --- | --- |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Selecione uma aproximação e abra o objeto |
| <kbd>/</kbd> <kbd>Delete</kbd> | Busque por nome ou ID e limpe a busca |
| <kbd>1</kbd> <kbd>2</kbd> | Alterne entre a visão geral e a tabela |
| <kbd>N</kbd> <kbd>[</kbd> <kbd>]</kbd> | Siga os registros recentes ou desloque a janela de datas |
| <kbd>R</kbd> <kbd>H</kbd> <kbd>S</kbd> | Recarregue o banco, filtre os potencialmente perigosos ou alterne a ordenação |
| <kbd>Espaço</kbd> <kbd>P</kbd> <kbd>Q</kbd> | Pause a simulação, mude a projeção ou feche o terminal |

[Manual completo do terminal](docs/orbital-terminal.md)

<details>
<summary><strong>Abrir o painel web</strong></summary>

Na raiz do repositório, inicie a API com `cargo run --bin orbital`. Em outro terminal:

```sh
cd frontend
npm ci
npm run dev
```

Abra `http://localhost:5173`. O Vite encaminha `/api` para `http://127.0.0.1:3080`. Configure `ORBITAL_API_URL` no ambiente do Vite se mudar o endereço da API.

</details>

## API

| Método | Rota | Resposta |
| --- | --- | --- |
| `GET` | `/health` | Estado do servidor HTTP |
| `GET` | `/api/v1/asteroids` | Asteroides com aproximações no período |
| `GET` | `/api/v1/asteroids/hazardous` | Asteroides classificados como potencialmente perigosos |
| `GET` | `/api/v1/asteroids/search` | Busca com filtros, ordenação e paginação |
| `GET` | `/api/v1/asteroids/analytics` | Estatísticas, histogramas, série diária e correlação |

```sh
curl "http://localhost:3080/api/v1/asteroids/search?start_date=2026-12-01&end_date=2026-12-08&sort=distance&page=1&limit=10"
```

## Validação científica

O terminal identifica previsões armazenadas como `PREDICTED`, resultados derivados como `COMPUTED` e a visualização orbital como `SIMULATED`. A propagação de dois corpos usa os elementos orbitais e o referencial documentados para cada simulação. A validação registra o conjunto de dados, a época, o referencial e o erro medido em cada comparação.

[Métodos, resultados e limitações da validação](docs/scientific-validation.md)

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

Os testes de integração exigem `DATABASE_URL` e um usuário PostgreSQL com permissão para criar bancos de teste. [Decisão de arquitetura da persistência](docs/adr/0001-postgresql-persistence.md)

---

<div align="center">
  <a href="https://github.com/fernandobelterdeoliveira">
    <img src="https://img.shields.io/badge/Fernando%20Belter%20Oliveira-111827?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Perfil de Fernando Belter Oliveira no GitHub" />
  </a>
  <br />
  <img src="https://capsule-render.vercel.app/api?type=waving&amp;color=0:38BDF8,50:A78BFA,100:22C55E&amp;height=110&amp;section=footer" alt="" width="100%" />
</div>
