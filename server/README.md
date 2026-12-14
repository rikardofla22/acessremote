# Servidor de Sinalização - Access Remote

Servidor WebSocket leve para pareamento P2P entre Cliente e Técnico.

## Instalação

```bash
npm install
```

## Desenvolvimento

```bash
npm run dev
```

## Build e Produção

```bash
npm run build
npm start
```

## Variáveis de Ambiente

- `PORT`: Porta do servidor (padrão: 8080)

## Endpoints

- `GET /health`: Health check do servidor
- `WS /`: Conexão WebSocket para sinalização

## Deploy

Compatível com:
- Render.com
- Railway.app
- Heroku
- VPS com Node.js

## Protocolo de Mensagens

### Cliente registrando (gerando ID)
```json
{
  "type": "register",
  "peerId": "123456789",
  "password": "ABC123",
  "role": "client"
}
```

### Técnico conectando
```json
{
  "type": "connect",
  "from": "987654321",
  "to": "123456789",
  "password": "ABC123"
}
```

### Troca de sinais WebRTC
```json
{
  "type": "signal",
  "from": "987654321",
  "to": "123456789",
  "signal": { "type": "offer", "sdp": "..." }
}
```
