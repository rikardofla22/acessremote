# 🚀 Como Subir para o GitHub (MANUAL)

## ⚠️ Problema: Git 2.55 com SHA-256

Sua versão do Git é muito nova e está usando SHA-256 por padrão, mas o GitHub ainda não suporta totalmente.

---

## ✅ SOLUÇÃO 1: Usar GitHub Desktop (MAIS FÁCIL)

### 1. Baixe e instale GitHub Desktop
🔗 https://desktop.github.com/

### 2. Abra o GitHub Desktop

### 3. File → Add Local Repository
- Selecione: `C:\projetos\Acess-remote`
- Se pedir para criar repositório, confirme

### 4. Publique
- Botão **"Publish repository"**
- Desmarque "Keep this code private" (se quiser público)
- Nome: `acessremote`
- Clique **"Publish repository"**

### ✅ PRONTO! Em 2 minutos está no GitHub!

---

## ✅ SOLUÇÃO 2: Git Command Line (Forçar SHA-1)

Siga EXATAMENTE estes comandos:

```powershell
# 1. Entre na pasta
cd c:\projetos\Acess-remote

# 2. Remove .git existente
Remove-Item -Recurse -Force .git -ErrorAction SilentlyContinue

# 3. Configure SHA-1 globalmente (temporário)
git config --global init.defaultObjectFormat sha1

# 4. Inicialize o repositório
git init

# 5. Configure o remote
git remote add origin https://github.com/rikardofla22/acessremote.git

# 6. Adicione os arquivos
git add .

# 7. Faça o commit
git commit -m "Initial commit: Access Remote v1.0

✅ Servidor Node.js + TypeScript
✅ Cliente Windows em Rust  
✅ Sistema P2P com WebRTC
✅ Documentação completa
"

# 8. Renomeie para main
git branch -M main

# 9. Push (abrirá navegador para autenticar)
git push -u origin main

# 10. Volte SHA-256 se preferir (opcional)
git config --global --unset init.defaultObjectFormat
```

---

## ✅ SOLUÇÃO 3: Usar o GitHub Web (Upload Direto)

### 1. Vá para: https://github.com/rikardofla22/acessremote

### 2. Clique em "uploading an existing file"

### 3. Arraste TODA a pasta para o navegador
- Ou clique "choose your files" e selecione tudo

### 4. Adicione mensagem de commit:
```
Initial commit: Access Remote v1.0
```

### 5. Clique "Commit changes"

**Desvantagem:** Upload pode demorar por causa dos arquivos

---

## 🎯 Minha Recomendação

**Use GitHub Desktop** (Solução 1):
- ✅ Mais fácil
- ✅ Mais rápido  
- ✅ Interface gráfica
- ✅ Sem problemas de SHA
- ✅ 2 minutos no máximo

**Link:** https://desktop.github.com/

---

## 📝 Depois de subir

Verifique em: https://github.com/rikardofla22/acessremote

Deve aparecer:
- ✅ 50 arquivos
- ✅ README.md visível
- ✅ Pastas: server/, client-windows/
- ✅ Documentação completa

---

## 🔐 Autenticação

Se pedir login:
- **Usuário:** rikardofla22
- **Senha:** Sua senha do GitHub

Ou:
- Use **Personal Access Token** em vez de senha
- GitHub.com → Settings → Developer settings → Personal access tokens

---

## ✨ Status dos Arquivos

```
✅ Código pronto (50 arquivos)
✅ Compilado e funcionando
✅ Documentação completa
✅ .gitignore configurado
⏳ Falta apenas fazer o push
```

---

**Escolha Solução 1 (GitHub Desktop) para subir em 2 minutos!** 🚀
