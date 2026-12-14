/**
 * index.ts - Ponto de entrada do servidor de sinalização WebRTC
 * 
 * Servidor de custo zero para pareamento P2P via WebRTC
 * Deploy gratuito: Render.com, Fly.io, Railway.app
 */

import express from 'express';
import { createServer } from 'http';
import { WebSocketServer } from 'ws';
import rateLimit from 'express-rate-limit';
import { handleMessage, handleClose, getPeerStats } from './signaling.js';
import { cleanExpiredSessions, getSessionStats } from './auth.js';

const app = express();
const PORT = process.env.PORT ? parseInt(process.env.PORT) : 8080;

// Rate limiting para proteger contra ataques de força bruta
const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutos
  max: 100, // Máximo 100 requisições por IP
  message: 'Muitas tentativas. Tente novamente em 15 minutos.',
  standardHeaders: true,
  legacyHeaders: false,
});

app.use(limiter);
app.use(express.json());

// Health check endpoint (para UptimeRobot / Render)
app.get('/health', (req, res) => {
  res.json({ 
    status: 'ok', 
    uptime: process.uptime(),
    version: '1.0.0',
    timestamp: new Date().toISOString()
  });
});

// Endpoint para configuração STUN/TURN (retorna servidores ICE)
app.get('/ice-config', (req, res) => {
  const iceServers: Array<{ urls: string; username?: string; credential?: string }> = [
    // STUN gratuito do Google
    { urls: 'stun:stun.l.google.com:19302' },
    { urls: 'stun:stun1.l.google.com:19302' },
  ];

  // TURN opcional via variáveis de ambiente (Cloudflare TURN / Metered)
  if (process.env.TURN_URL && process.env.TURN_USERNAME && process.env.TURN_CREDENTIAL) {
    iceServers.push({
      urls: process.env.TURN_URL,
      username: process.env.TURN_USERNAME,
      credential: process.env.TURN_CREDENTIAL,
    });
  }

  res.json({ iceServers });
});

// Endpoint para estatísticas (útil para monitoramento)
app.get('/stats', (req, res) => {
  const peerStats = getPeerStats();
  const sessionStats = getSessionStats();
  
  res.json({
    peers: peerStats,
    sessions: sessionStats,
    uptime: process.uptime(),
    timestamp: new Date().toISOString()
  });
});

// Cria servidor HTTP
const server = createServer(app);

// Inicia o servidor WebSocket
const wss = new WebSocketServer({ server, path: '/ws' });

wss.on('connection', (ws, req) => {
  const ip = req.socket.remoteAddress || 'unknown';
  console.log(`[Server] Nova conexão WebSocket de ${ip}`);

  ws.on('message', (data) => {
    try {
      handleMessage(ws, data.toString());
    } catch (error) {
      console.error('[Server] Erro ao processar mensagem:', error);
      ws.send(JSON.stringify({
        type: 'error',
        error: 'Erro interno do servidor'
      }));
    }
  });

  ws.on('close', () => {
    console.log('[Server] Conexão WebSocket fechada');
    handleClose(ws);
  });

  ws.on('error', (error) => {
    console.error('[Server] Erro no WebSocket:', error);
  });
});

// Inicia o servidor
server.listen(PORT, () => {
  console.log(`
╔═══════════════════════════════════════════════════════════╗
║  🚀 Access Remote - Servidor de Sinalização WebRTC       ║
║  Porta: ${PORT}                                               ║
║  Health: http://localhost:${PORT}/health                     ║
║  WebSocket: ws://localhost:${PORT}/ws                        ║
╚═══════════════════════════════════════════════════════════╝
  `);
});

// Limpa sessões expiradas a cada 1 hora
setInterval(() => {
  cleanExpiredSessions();
}, 60 * 60 * 1000);

// Tratamento de sinais de encerramento
const shutdown = () => {
  console.log('[Server] Encerrando servidor gracefully...');
  server.close(() => {
    console.log('[Server] Servidor encerrado');
    process.exit(0);
  });
  
  // Força encerramento após 10 segundos
  setTimeout(() => {
    console.error('[Server] Encerramento forçado');
    process.exit(1);
  }, 10000);
};

process.on('SIGTERM', shutdown);
process.on('SIGINT', shutdown);
