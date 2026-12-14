# ⚡ Comandos Essenciais - Access Remote

Referência rápida para desenvolvedores.

---

## 🖥️ Servidor (Node.js)

### Primeira Instalação
```bash
cd server
npm install
```

### Desenvolvimento
```bash
npm run dev      # TypeScript com hot reload (via ts-node)
```

### Produção
```bash
npm run build    # Compila TypeScript → JavaScript (pasta dist/)
npm start        # Inicia servidor em produção
```

### Verificação
```bash
curl http://localhost:8080/health
curl http://localhost:8080/ice-config
```

### Variáveis de Ambiente
```bash
# Porta customizada
PORT=3000 npm start

# TURN opcional (Metered ou Cloudflare)
TURN_URL="turn:a.relay.metered.ca:80" \
TURN_USERNAME="seu_user" \
TURN_CREDENTIAL="sua_senha" \
npm start
```

---

## 💻 Cliente Windows (Rust)

### Pré-requisitos
```bash
# Instalar Rust (https://rustup.rs/)
rustup install stable-msvc
rustup default stable-msvc

# Verificar instalação
rustc --version
cargo --version
```

### Primeira Compilação (~10 min)
```bash
cd client-windows
cargo build --release
```

### Compilações Subsequentes (~1-2 min)
```bash
cargo build --release
```

### Executar sem Compilar (modo dev, mais rápido)
```bash
cargo run
```

### Executar Otimizado (release)
```bash
cargo run --release
```

### Verificar Erros sem Compilar Totalmente
```bash
cargo check
```

### Executar Testes
```bash
cargo test
```

### Limpar Build (libera ~2 GB)
```bash
cargo clean
```

### Executável Final
```
client-windows\target\release\access-remote-client.exe
```

---

## 🧪 Teste Local (2 Instâncias)

### Terminal 1 - Servidor
```bash
cd server
npm start
```

### Terminal 2 - Cliente 1 (Simula usuário remoto)
```bash
cd client-windows
cargo run --release
```
1. Clique em **"Gerar ID e Senha"**
2. **Copie o ID e Senha**

### Terminal 3 - Cliente 2 (Simula técnico)
```bash
cd client-windows
cargo run --release
```
1. Cole o **ID** e **Senha** do Cliente 1
2. Clique em **"Conectar"**

**Resultado esperado:** Ambos mostram "Conectado com sucesso"

---

## 🌐 Deploy Produção

### Render.com
1. Fork repo → Render.com → New Web Service
2. Root Directory: `server`
3. Build: `npm install && npm run build`
4. Start: `npm start`
5. ✅ Deploy!

### Fly.io
```bash
cd server
fly auth login
fly launch
fly deploy
```

### Railway.app
1. Import from GitHub
2. Root: `/server`
3. ✅ Auto-deploy!

---

## 🔍 Debug e Logs

### Servidor - Logs Detalhados
```bash
# Windows PowerShell
$env:DEBUG="*"
npm start

# Linux/Mac
DEBUG=* npm start
```

### Cliente - Logs Rust
```bash
# Windows PowerShell
$env:RUST_LOG="debug"
cargo run

# Apenas módulo específico
$env:RUST_LOG="access_remote_client::capture=debug"
cargo run
```

### Verificar Porta em Uso
```bash
# Windows
netstat -ano | findstr :8080

# Matar processo
taskkill /PID <PID> /F
```

---

## 🛠️ Manutenção

### Atualizar Dependências (Servidor)
```bash
cd server
npm update
npm audit fix
```

### Atualizar Dependências (Cliente)
```bash
cd client-windows
cargo update
```

### Verificar Vulnerabilidades
```bash
# Servidor
npm audit

# Cliente (instalar cargo-audit)
cargo install cargo-audit
cargo audit
```

---

## 📦 Build para Distribuição

### Cliente Windows (Executável Único)
```bash
cd client-windows
cargo build --release
# → target\release\access-remote-client.exe (~12 MB)
```

### Reduzir Tamanho (Opcional - UPX)
```bash
# Baixar UPX: https://upx.github.io/
upx --best --lzma target\release\access-remote-client.exe
# Pode reduzir para ~5-8 MB
```

### Verificar Tamanho do Executável
```bash
# Windows PowerShell
(Get-Item .\target\release\access-remote-client.exe).Length / 1MB
```

---

## 🔄 Git Workflow

### Primeira vez
```bash
git clone <repo>
cd Acess-remote
```

### Trabalhar em feature
```bash
git checkout -b feature/nova-funcionalidade
# ... faça mudanças ...
git add .
git commit -m "Adiciona nova funcionalidade"
git push origin feature/nova-funcionalidade
```

### Atualizar com main
```bash
git checkout main
git pull
git checkout feature/sua-feature
git merge main
```

---

## 📊 Estatísticas do Projeto

### Contar Linhas de Código
```bash
# PowerShell - Servidor (TypeScript)
(Get-ChildItem -Path .\server\src -Recurse -File -Filter *.ts | Get-Content | Measure-Object -Line).Lines

# PowerShell - Cliente (Rust)
(Get-ChildItem -Path .\client-windows\src -Recurse -File -Filter *.rs | Get-Content | Measure-Object -Line).Lines
```

### Tamanho do Repositório
```bash
# PowerShell
(Get-ChildItem -Recurse | Measure-Object -Property Length -Sum).Sum / 1MB
```

---

## 🚨 Troubleshooting

### Servidor não inicia
```bash
# Verificar Node.js instalado
node --version
npm --version

# Reinstalar dependências
rm -rf node_modules package-lock.json
npm install
```

### Cliente não compila
```bash
# Verificar Rust + MSVC toolchain
rustc --version
rustup show

# Reinstalar toolchain
rustup update
rustup toolchain install stable-msvc
rustup default stable-msvc
```

### "LINK: fatal error LNK1181: cannot open input file 'msvcrt.lib'"
**Solução:** Instalar Visual Studio Build Tools  
https://visualstudio.microsoft.com/visual-cpp-build-tools/

Selecione: **"Desktop development with C++"**

### WebSocket connection refused
```bash
# Verificar se servidor está rodando
curl http://localhost:8080/health

# Verificar firewall/antivírus
```

---

## 📚 Documentação Rápida

- **Visão Geral:** `README.md`
- **Execução & Deploy:** `GUIA-RAPIDO.md`
- **Instalação:** `INSTALACAO.md`
- **Arquitetura:** `AGENTS.md`
- **Entrega:** `ENTREGA-FINAL.md`
- **Este arquivo:** Referência de comandos

---

## 🎯 Comandos Mais Usados (Top 5)

```bash
# 1. Iniciar servidor
cd server && npm start

# 2. Executar cliente (dev)
cd client-windows && cargo run

# 3. Build otimizado do cliente
cd client-windows && cargo build --release

# 4. Verificar compilação sem buildar
cd client-windows && cargo check

# 5. Testar servidor
curl http://localhost:8080/health
```

---

**Dica:** Adicione alias no PowerShell profile para comandos frequentes:

```powershell
# $PROFILE

function Start-Server { Set-Location C:\projetos\Acess-remote\server; npm start }
function Start-Client { Set-Location C:\projetos\Acess-remote\client-windows; cargo run --release }

Set-Alias -Name srv -Value Start-Server
Set-Alias -Name cli -Value Start-Client
```

Uso: `srv` ou `cli`
