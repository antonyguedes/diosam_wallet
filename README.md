<div align="center">

# 💎 Diosan Wallet

### Projeto Final — Bootcamp Rust Full Stack Developer
**DIO | Santander**

[![Rust](https://img.shields.io/badge/Rust-1.77%2B-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Solana](https://img.shields.io/badge/Solana-Web3-9945FF?style=for-the-badge&logo=solana)](https://solana.com/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-336791?style=for-the-badge&logo=postgresql)](https://www.postgresql.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)](LICENSE)

*Uma carteira de investimentos em criptomoedas com tokenização real na blockchain Solana.*

</div>

---

## 📖 Sobre o Projeto

O **Diosan Wallet** é o projeto final do **Bootcamp Rust Full Stack Developer** promovido pela **DIO em parceria com o Santander**. O objetivo é demonstrar, de ponta a ponta, o desenvolvimento de uma aplicação web completa utilizando Rust.

O diferencial deste projeto está no **upgrade Web3**: em vez de apenas simular ativos financeiros em um banco de dados relacional, a plataforma realiza operações reais na blockchain da Solana. Usuários autenticados podem conectar suas carteiras **Phantom**, adquirir tokens **SAN (SanCoin)** e receber **SOL** diretamente em seus endereços on-chain.

---

## 🏗️ Arquitetura

```
┌─────────────────────────────────────────────────────────┐
│                     Navegador (Web)                     │
│              Phantom Wallet Extension                   │
└────────────────────────┬────────────────────────────────┘
                         │ HTTP / Web3 RPC
┌────────────────────────▼────────────────────────────────┐
│              Backend Rust (Axum + Askama)               │
│  ┌───────────────────┐   ┌─────────────────────────┐    │
│  │  Routes / Handlers│   │     Solana Module       │    │
│  │  (frontend.rs)    │   │     (solana.rs)         │    │
│  └────────┬──────────┘   └──────────┬──────────────┘    │
│           │                         │                   │
│  ┌────────▼──────────┐   ┌──────────▼──────────────┐    │
│  │   Repository      │   │  CLI: spl-token / solana│    │
│  │   (SQLx + PgPool) │   │  tokio::process::Command│    │
│  └────────┬──────────┘   └──────────┬──────────────┘    │
└───────────┼──────────────────────────┼──────────────────┘
            │                          │ JSON RPC / CLI
┌───────────▼──────┐      ┌────────────▼────────────────┐
│  PostgreSQL 17   │      │  solana-test-validator      │
│  (Docker :5433)  │      │  Localnet (:8899 / :8900)   │
└──────────────────┘      └─────────────────────────────┘
```


## 🔬 Como Funciona o Web3

### O Token SAN (SanCoin)
O SanCoin utiliza o **SPL Token Program**, o padrão nativo da Solana para tokens fungíveis (equivalente ao ERC-20 do Ethereum). A plataforma cria um token com `spl-token create-token`, obtendo um endereço único que representa o "contrato" do SanCoin.

### Fluxo de Compra de Ativos
```
Usuário clica "Adicionar Ativo"
        │
        ▼
Backend valida carteira Solana vinculada
        │
        ├── Asset = "SanCoin" ──► spl-token create-account (cria ATA se necessário)
        │                         spl-token mint → SAN creditado on-chain
        │
        └── Asset = "Solana"  ──► solana transfer → SOL transferido on-chain
        │
        ▼
Registro gravado no PostgreSQL (histórico)
        │
        ▼
Dashboard recarrega: saldo lido da blockchain em tempo real
```

### Autoridade da Plataforma (`platform.json`)
O arquivo `platform.json` é a carteira privada da plataforma — a "chave da impressora de dinheiro". Ela é definida como **Mint Authority** do SanCoin e **Fee Payer** de todas as transações. Isso permite que os usuários recebam tokens sem precisar ter SOL previamente para pagar taxas de rede (**Sponsored Transactions**).


## 🚀 Como Rodar

### Pré-requisitos

  Rust 
  Docker 
  Solana CLI
  SQLx CLI 
  Phantom Wallet (extensão do navegador) 

---

### 1. Clone o Repositório

```bash
git clone https://github.com/seu-usuario/diosan-wallet.git
cd diosan-wallet
```

### 2. Configure as Variáveis de Ambiente

Crie o arquivo `.env` na raiz do projeto:

```env
DATABASE_URL=postgresql://postgres:postgres@localhost:5433/postgres
SAN_TOKEN_ADDRESS=<endereço-gerado-no-passo-5>
```

> O `SAN_TOKEN_ADDRESS` será gerado no **Passo 5**.

### 3. Suba o Banco de Dados

```bash
docker compose up -d
```

### 4. Inicie o Validador Local da Solana

Em um terminal separado, mantenha o validador rodando:

```bash
solana-test-validator
```

> O validador sobe em `localhost:8899` (RPC) e `localhost:8900` (WebSocket).

### 5. Configure a Carteira da Plataforma e Crie o Token SAN

```bash
# Gere a keypair da plataforma (guarde este arquivo com segurança!)
solana-keygen new --outfile platform.json

# Abasteça a plataforma com SOL de teste para pagar as taxas
solana airdrop 100 platform.json --url localhost

# Crie o token SAN (copie o endereço "Address:" gerado)
spl-token create-token \
  --decimals 2 \
  --fee-payer platform.json \
  --mint-authority platform.json \
  --url localhost
```

Atualize o `.env` com o endereço do token gerado:
```env
SAN_TOKEN_ADDRESS=<Address: gerado acima>
```

### 6. Rode as Migrations do Banco de Dados

```bash
cargo sqlx migrate run
```

### 7. Inicie a Aplicação

```bash
cargo run
```

A aplicação estará disponível em: **http://localhost:3000**

---

## 🦊 Conectando a Phantom Wallet

1. Instale a extensão [Phantom Wallet](https://phantom.app/) no seu navegador.
2. Abra a Phantom e acesse **Configurações → Mudar Rede → Localnet**.
3. Na plataforma Diosan Wallet, faça login ou registre-se.
4. No Dashboard, clique em **"Conectar Phantom"** e aprove a conexão.
5. Sua chave pública Solana será vinculada à sua conta.

> **Dica:** Para ter SOL de teste na sua carteira Phantom da Localnet, use:
> ```bash
> solana airdrop 10 <SUA_PUBKEY_PHANTOM> --url localhost
> ```

---

## 💡 Comandos Úteis

```bash
# Verificar saldo da plataforma
solana balance platform.json --url localhost

# Reabastecer a plataforma (se as taxas acabarem)
solana airdrop 100 platform.json --url localhost

# Ver saldo de SAN de um usuário
spl-token balance <SAN_TOKEN_ADDRESS> --owner <PUBKEY_USUARIO> --url localhost

# Limpar o banco para testes
docker exec <container-db> psql -U postgres -d postgres \
  -c "TRUNCATE user_assets, users RESTART IDENTITY CASCADE;"

# Resetar o validador Solana (apaga todo o estado da blockchain)
solana-test-validator --reset
```

---

## 🛠️ Stack Tecnológica

| Camada | Tecnologia |
|---|---|
| **Backend** | Rust, Axum, Tokio |
| **Templates** | Askama (HTML Server-Side Rendering) |
| **Banco de Dados** | PostgreSQL 17, SQLx, Docker |
| **Autenticação** | JWT (jwt-simple), password-auth |
| **Blockchain** | Solana (Localnet), SPL Token Program |
| **Wallet** | Phantom Wallet (extensão do navegador) |
| **Frontend** | HTML, TailwindCSS CDN, JavaScript |
| **Estilo** | Glassmorphism, dark mode, animações CSS |

---

## 📁 Estrutura do Projeto

```
diosan-wallet/
├── migrations/          # Migrations do banco de dados (SQLx)
├── src/
│   ├── auth/            # Autenticação e JWT
│   ├── routes/
│   │   ├── api.rs       # Rotas da API REST
│   │   └── frontend.rs  # Rotas e handlers do dashboard
│   ├── app.rs           # Configuração do servidor Axum
│   ├── error.rs         # Tipos de erro da aplicação
│   ├── models.rs        # Modelos de dados (structs)
│   ├── repository.rs    # Camada de acesso ao banco de dados
│   ├── solana.rs        # Integração com a blockchain Solana
│   └── main.rs          # Ponto de entrada
├── templates/           # Templates HTML (Askama)
│   ├── dashboard.html   # Dashboard principal
│   └── login.html       # Página de login/registro
├── platform.json        # ⚠️ Keypair da plataforma (NÃO versionar!)
├── .env                 # Variáveis de ambiente (NÃO versionar!)
├── Cargo.toml           # Dependências Rust
├── docker-compose.yml   # Configuração do PostgreSQL
└── README.md
```

<div align="center">

Desenvolvido com ❤️ e 🦀 para o Bootcamp **DIO | Santander — Rust Full Stack Developer**

</div>
