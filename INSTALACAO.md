# 🛠️ Guia de Instalação - Access Remote

## Pré-requisitos

### 1. Node.js (para o Servidor)
✅ **Já instalado** - Versão detectada: v24.20.0

### 2. Rust (para o Cliente Windows)
❌ **Não instalado** - Necessário instalar

#### Como instalar o Rust:

**Opção 1: Via rustup (Recomendado)**
1. Baixe o instalador: https://rustup.rs/
2. Execute `rustup-init.exe`
3. Siga as instruções padrão (pressione Enter)
4. Reinicie o terminal após a instalação
5. Verifique: `rustc --version`

**Opção 2: Via winget (Windows Package Manager)**
```bash
winget install Rustlang.Rustup
```

**Opção 3: Via Chocolatey**
```bash
choco install rust
```

#### Verificação da Instalação
Após instalar, abra um **novo terminal** e execute:
```bash
rustc --version
cargo --version
```

Deve exibir algo como:
```
rustc 1.75.0 (82e1608df 2023-12-21)
cargo 1.75.0 (1d8b05cdd 2023-11-20)
```

### 3. Visual Studio Build Tools (Necessário para Rust no Windows)

O Rust no Windows precisa do MSVC (Microsoft Visual C++) para compilar.

**Se você já tem o Visual Studio instalado:** ✅ Pronto!

**Se não tem:**
1. Baixe: https://visualstudio.microsoft.com/visual-cpp-build-tools/
2. Execute o instalador
3. Selecione: **"Desenvolvimento para Desktop com C++"**
4. Instale (pode levar ~6 GB)

Alternativamente, o instalador do Rust (`rustup-init`) oferecerá para baixar automaticamente.

## 🚀 Instalação do Projeto

### Passo 1: Instalar dependências do Servidor
```bash
cd c:\projetos\Acess-remote\server
npm install
```

✅ **Status:** Concluído (101 pacotes instalados)

### Passo 2: Compilar o Servidor
```bash
npm run build
```

✅ **Status:** Concluído (TypeScript compilado para JavaScript)

### Passo 3: Testar o Servidor
```bash
npm start
```

Deve exibir:
```
[Server] Servidor HTTP rodando na porta 8080
[Server] Servidor de sinalização iniciado com sucesso
```

Teste o health check:
```bash
curl http://localhost:8080/health
# Resposta esperada: {"status":"ok","uptime":XX.XX}
```

✅ **Status:** Testado e funcionando

### Passo 4: Compilar o Cliente Windows (após instalar Rust)

**Primeira compilação (pode demorar 10-15 minutos):**
```bash
cd c:\projetos\Acess-remote\client-windows
cargo build --release
```

O executável estará em:
```
c:\projetos\Acess-remote\client-windows\target\release\access-remote-client.exe
```

**Compilações subsequentes:** ~1-2 minutos

### Passo 5: Executar o Cliente
```bash
# Modo desenvolvimento (compilação rápida)
cargo run

# Modo release (otimizado)
cargo run --release

# Ou executar o .exe diretamente
.\target\release\access-remote-client.exe
```

## 📦 Dependências do Projeto

### Servidor (Node.js)
```json
{
  "dependencies": {
    "ws": "^8.16.0",           // WebSocket server
    "express": "^4.18.2"       // HTTP server
  },
  "devDependencies": {
    "@types/ws": "^8.5.10",
    "@types/express": "^4.17.21",
    "@types/node": "^20.11.5",
    "typescript": "^5.3.3",
    "ts-node": "^10.9.2"
  }
}
```

### Cliente (Rust)
```toml
[dependencies]
eframe = "0.27"              # GUI framework
egui = "0.27"                # Immediate mode UI
tokio = "1.36"               # Async runtime
tokio-tungstenite = "0.21"   # WebSocket client
serde = "1.0"                # JSON serialization
serde_json = "1.0"
windows = "0.54"             # Windows API
anyhow = "1.0"               # Error handling
log = "0.4"                  # Logging
rand = "0.8"                 # Random ID/password
```

## 🔧 Troubleshooting

### Erro: "linker 'link.exe' not found"
**Causa:** Visual Studio Build Tools não instalado
**Solução:** Instale o VS Build Tools (veja Passo 3 acima)

### Erro: "npm: command not found"
**Causa:** Node.js não está no PATH
**Solução:** Reinicie o terminal ou adicione Node.js ao PATH manualmente

### Erro: "EADDRINUSE: address already in use :::8080"
**Causa:** Porta 8080 já está em uso
**Solução:** 
```bash
# Encontre o processo
netstat -ano | findstr :8080
# Mate o processo (substitua PID)
taskkill /PID <PID> /F
```

Ou altere a porta:
```bash
# Windows PowerShell
$env:PORT=8081
npm start
```

### Erro: "failed to compile" no Rust
**Causa:** Dependências incompatíveis ou código com erro
**Solução:**
```bash
# Limpe o cache
cargo clean
# Recompile
cargo build
```

## ✅ Checklist de Instalação

- [x] Node.js instalado e funcionando
- [x] Dependências do servidor instaladas (npm install)
- [x] Servidor compilado (npm run build)
- [x] Servidor testado e rodando
- [ ] Rust instalado (rustc + cargo)
- [ ] Visual Studio Build Tools instalado
- [ ] Cliente Windows compilado (cargo build --release)
- [ ] Cliente Windows testado (executável rodando)

## 🎯 Próximo Passo

Após instalar o Rust e compilar o cliente:
1. Inicie o servidor: `cd server && npm start`
2. Abra duas instâncias do cliente
3. Teste o pareamento via ID/Senha
4. Verifique os logs no servidor

Veja `FASE1-COMPLETA.md` para instruções detalhadas de teste.

---

**Dúvidas?** Consulte o README.md ou o STATUS.md para mais informações.
