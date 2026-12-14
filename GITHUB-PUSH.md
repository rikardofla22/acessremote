# 🚀 Como Subir para o GitHub

## ⚠️ Problema Atual

```
fatal: the receiving end does not support this repository's hash algorithm
```

**Causa:** O Git local está usando SHA-256, mas o GitHub ainda usa SHA-1.

---

## ✅ Solução: Recriar Repositório com SHA-1

### Passo 1: Remover repositório Git atual
```bash
cd c:\projetos\Acess-remote
Remove-Item -Recurse -Force .git
```

### Passo 2: Inicializar com SHA-1 (compatível com GitHub)
```bash
git init --object-format=sha1
```

### Passo 3: Adicionar remote
```bash
git remote add origin https://github.com/rikardofla22/acessremote.git
```

### Passo 4: Adicionar arquivos
```bash
git add .
```

### Passo 5: Criar commit
```bash
git commit -m "Initial commit: Access Remote v1.0 - Sistema de acesso remoto completo

✅ Servidor Node.js com WebSocket (sinalização P2P)
✅ Cliente Windows em Rust (~12 MB)
✅ Captura DXGI + encoder JPEG
✅ Controle remoto (mouse + keyboard)
✅ Arquitetura de custo zero (STUN gratuito)
✅ Documentação completa (15 arquivos .md)

Stack: Node.js + TypeScript + Rust + egui + WebRTC
"
```

### Passo 6: Renomear branch
```bash
git branch -M main
```

### Passo 7: Push
```bash
git push -u origin main
```

**Nota:** Pode pedir autenticação no navegador.

---

## 🔄 Alternativa: Usar GitHub Desktop

Se der problema com linha de comando:

1. **Baixe:** https://desktop.github.com/
2. **Instale** GitHub Desktop
3. **File → Add Local Repository**
4. Selecione: `c:\projetos\Acess-remote`
5. **Publish repository** → Escolha `rikardofla22/acessremote`
6. ✅ Pronto!

---

## 📝 Comandos Completos (Copiar e Colar)

```powershell
# 1. Remover .git antigo
cd c:\projetos\Acess-remote
Remove-Item -Recurse -Force .git -ErrorAction SilentlyContinue

# 2. Inicializar com SHA-1
git init --object-format=sha1

# 3. Configurar remote
git remote add origin https://github.com/rikardofla22/acessremote.git

# 4. Adicionar tudo
git add .

# 5. Commit
git commit -m "Initial commit: Access Remote v1.0"

# 6. Branch main
git branch -M main

# 7. Push (pode abrir navegador para autenticar)
git push -u origin main
```

---

## ✅ Depois de subir:

### Verificar no GitHub:
1. Acesse: https://github.com/rikardofla22/acessremote
2. Deve aparecer todos os arquivos
3. README.md será exibido automaticamente

### Configurar GitHub Pages (opcional):
1. Settings → Pages
2. Source: Deploy from a branch
3. Branch: main → /(root)
4. Save

Seu projeto ficará em: https://rikardofla22.github.io/acessremote

---

## 🎯 Arquivos que serão enviados:

```
✅ README.md (documentação principal)
✅ server/ (Node.js + TypeScript)
✅ client-windows/ (Rust + código fonte)
✅ 15 arquivos .md (documentação completa)
✅ .gitignore (já configurado)
```

**Nota:** `target/` e `node_modules/` não serão enviados (já estão no .gitignore)

---

## 🔐 Autenticação

Se pedir usuário/senha:
- **Usuário:** rikardofla22
- **Senha:** Use Personal Access Token (não a senha da conta)

**Como criar token:**
1. GitHub.com → Settings → Developer settings
2. Personal access tokens → Tokens (classic)
3. Generate new token
4. Marque: `repo` (full control)
5. Generate token
6. Copie o token (só aparece uma vez!)
7. Use como senha ao fazer `git push`

---

## ✨ Resultado Final

Depois de subir, o repositório terá:
- ⭐ Código completo funcional
- 📚 Documentação profissional
- 🚀 Pronto para outros contribuírem
- 📦 Pronto para deploy em Render/Fly/Railway

---

**Status:** ⏳ Aguardando recriação do repositório com SHA-1
