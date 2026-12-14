# 🚀 Guia Rápido - Access Remote

## Execução Local (Desenvolvimento)

### 1. Servidor de Sinalização

```bash
# Entre na pasta do servidor
cd server

# Instale dependências (primeira vez)
npm install

# Inicie o servidor
npm start
```

**Servidor rodará em:** `http://localhost:8080`
- Health check: http://localhost:8080/health
- WebSocket: ws://localhost:8080/ws
- ICE config: http://localhost:8080/ice-config

### 2. Cliente Windows

**Pré-requisito:** Rust instalado (https://rustup.rs/)

```bash
# Entre na pasta do cliente
cd client-windows

# Compile em modo release (otimizado)
cargo build --release

# Execute o cliente
cargo run --release
```

**Executável gerado em:**
```
client-windows\target\release\access-remote-client.exe
```

## Teste Local (2 Instâncias)

### Terminal 1 - Servidor
```bash
cd server
npm start
```

### Terminal 2 - Cliente 1 (simula o usuário remoto)
```bash
cd client-windows
cargo run --release
```

1. Clique em **"Gerar ID e Senha"**
2. Anote o ID e Senha exibidos

### Terminal 3 - Cliente 2 (simula o técnico)
```bash
cd client-windows
cargo run --release
```

1. Digite o ID e Senha do Cliente 1
2. Clique em **"Conectar"**
3. Ambos devem mostrar "Conectado com sucesso"

---

## 🌐 Deploy em Produção (Custo Zero)

### Opção 1: Render.com (Recomendado)

1. Crie conta em https://render.com
2. Clique em **"New" → "Web Service"**
3. Conecte seu repositório GitHub
4. Configure:
   - **Root Directory:** `server`
   - **Build Command:** `npm install && npm run build`
   - **Start Command:** `npm start`
   - **Plan:** Free

5. Deploy automático ao fazer push!

**URL do servidor:** `https://seu-app.onrender.com`

### Opção 2: Fly.io

```bash
# Instale o CLI do Fly.io
powershell -Command "irm https://fly.io/install.ps1 | iex"

# Entre na pasta do servidor
cd server

# Faça login no Fly.io
fly auth login

# Lance a aplicação
fly launch
# Responda: Sim para gerar Dockerfile

# Deploy
fly deploy
```

**URL do servidor:** `https://seu-app.fly.dev`

### Opção 3: Railway.app

1. Crie conta em https://railway.app
2. Click em **"New Project" → "Deploy from GitHub repo"**
3. Selecione o repositório
4. Configure:
   - **Root Directory:** `/server`
   - Detecta automaticamente Node.js
5. Deploy!

**URL do servidor:** `https://seu-app.up.railway.app`

---

## ⚙️ Configuração do Cliente para Servidor Remoto

### Método 1: Variável de Ambiente

```bash
# Windows PowerShell
$env:SERVER_URL="wss://seu-servidor.onrender.com/ws"
cargo run --release
```

### Método 2: Arquivo de Configuração

Crie `client-windows\config.json`:

```json
{
  "server_url": "wss://seu-servidor.onrender.com/ws"
}
```

### Método 3: Interface Gráfica

1. Abra o cliente
2. Digite a URL do servidor no campo "Servidor"
3. Clique em "Gerar ID e Senha" ou "Conectar"

---

## 🔧 Configuração TURN (Opcional)

Para redes com firewall restritivo, configure um servidor TURN:

### Usando Metered (Gratuito para começar)

1. Crie conta em https://www.metered.ca/tools/openrelay/
2. Obtenha as credenciais
3. Configure no servidor:

```bash
# Windows PowerShell
$env:TURN_URL="turn:a.relay.metered.ca:80"
$env:TURN_USERNAME="seu_username"
$env:TURN_CREDENTIAL="sua_credential"
npm start
```

### Usando Cloudflare Calls (Gratuito até 1000min/mês)

1. Entre em https://dash.cloudflare.com/
2. Vá em **"Calls" → "TURN"**
3. Copie as credenciais
4. Configure no servidor (mesma forma acima)

---

## 📦 Build Final para Distribuição

### Cliente Windows (Executável Único)

```bash
cd client-windows

# Compile em modo release otimizado
cargo build --release

# O executável está em:
# target\release\access-remote-client.exe (~10-15 MB)
```

### Reduzir ainda mais o tamanho (opcional)

```bash
# Instale UPX (compressor de executáveis)
# https://upx.github.io/

# Comprima o executável
upx --best --lzma target\release\access-remote-client.exe
# Pode reduzir para ~5-8 MB
```

---

## 🔍 Verificação de Funcionalidade

### Servidor Funcionando?
```bash
curl http://localhost:8080/health
# Resposta esperada: {"status":"ok","uptime":XX,"version":"1.0.0"}
```

### Cliente Compilando?
```bash
cd client-windows
cargo check
# Deve exibir "Finished" sem erros
```

### WebSocket Conectando?
Abra o DevTools do navegador em http://localhost:8080 e teste:

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');
ws.onopen = () => console.log('Conectado!');
ws.onerror = (e) => console.error('Erro:', e);
```

---

## 📊 Monitoramento Uptime (Gratuito)

### UptimeRobot

1. Crie conta em https://uptimerobot.com
2. Adicione monitor HTTP(S):
   - **URL:** `https://seu-servidor.onrender.com/health`
   - **Interval:** 5 minutos
3. Configure alertas por email

**Benefício:** Mantém o servidor Render acordado (evita sleep no plano free)

---

## 🐛 Troubleshooting

### Servidor não inicia
```bash
# Verifique se a porta 8080 está livre
netstat -ano | findstr :8080
```

### Cliente não compila
```bash
# Instale o Rust toolchain Windows MSVC
rustup install stable-msvc
rustup default stable-msvc
```

### Conexão WebSocket falha
- Certifique-se de usar `wss://` (com S) para HTTPS
- Use `ws://` apenas para localhost
- Verifique firewall e antivírus

### Captura de tela falha
- DXGI requer Windows 8+
- Fallback automático para GDI em sistemas antigos
- Requer permissões de captura de tela

---

## 📝 Logs e Debug

### Servidor
```bash
# Logs detalhados
npm start
# Mostra todas as conexões e sinalizações
```

### Cliente
```bash
# Logs detalhados
$env:RUST_LOG="debug"
cargo run --release
```

---

## ✅ Checklist de Produção

- [ ] Servidor deployed e acessível via HTTPS
- [ ] UptimeRobot configurado
- [ ] Cliente compilado em release
- [ ] Testado em máquina limpa (sem Rust/VS instalado)
- [ ] TURN configurado (se necessário para sua rede)
- [ ] Documentação entregue ao time

---

**Dúvidas?** Consulte README.md ou abra uma issue no repositório.
