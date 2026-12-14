/**
 * signaling.ts - Gerenciamento de salas, IDs e troca de mensagens WebRTC (SDP/ICE)
 * 
 * Protocolo de sinalização para estabelecer conexões P2P via WebRTC
 */

import { WebSocket } from 'ws';
import { validatePassword, registerSession, removeSession, recordFailedAttempt } from './auth.js';

export interface Peer {
  id: string;
  ws: WebSocket;
  role: 'client' | 'technician'; // Cliente aguarda conexão, Técnico se conecta
  connectedTo?: string; // ID do peer conectado
  connectedAt?: number; // Timestamp da conexão
}

// Armazena todos os peers conectados em memória (Map para O(1) lookup)
const peers = new Map<string, Peer>();

export interface SignalingMessage {
  type: 'register' | 'connect' | 'signal' | 'relay' | 'disconnect' | 'heartbeat' | 'error' | 'ice-config';
  from?: string;
  to?: string;
  peerId?: string;
  password?: string;
  role?: 'client' | 'technician';
  payload?: any;
  signal?: {
    type: 'offer' | 'answer' | 'ice-candidate';
    sdp?: string;
    candidate?: any; // RTCIceCandidateInit from WebRTC
  };
  error?: string;
  timestamp?: number;
}

/**
 * Processa mensagens recebidas do WebSocket
 */
export function handleMessage(ws: WebSocket, message: string): void {
  let msg: SignalingMessage;
  
  try {
    msg = JSON.parse(message);
  } catch (error) {
    sendError(ws, 'JSON inválido');
    return;
  }

  // Adiciona timestamp se não existir
  if (!msg.timestamp) {
    msg.timestamp = Date.now();
  }

  switch (msg.type) {
    case 'register':
      handleRegister(ws, msg);
      break;
    case 'connect':
      handleConnect(ws, msg);
      break;
    case 'signal':
      handleSignal(ws, msg);
      break;
    case 'relay':
      handleRelay(ws, msg);
      break;
    case 'disconnect':
      handleDisconnect(ws, msg);
      break;
    case 'heartbeat':
      // Responde ao ping do cliente
      ws.send(JSON.stringify({ type: 'heartbeat', timestamp: Date.now() }));
      break;
    default:
      sendError(ws, `Tipo de mensagem desconhecido: ${msg.type}`);
  }
}

/**
 * Registra um novo peer (Cliente gerando ID e Senha)
 */
function handleRegister(ws: WebSocket, msg: SignalingMessage): void {
  if (!msg.peerId || !msg.password || !msg.role) {
    sendError(ws, 'Dados de registro incompletos');
    return;
  }

  // Verifica se o ID já está em uso
  if (peers.has(msg.peerId)) {
    sendError(ws, 'ID já está em uso - gere outro');
    return;
  }

  // Registra a sessão com autenticação
  registerSession(msg.peerId, msg.password);

  // Adiciona o peer à lista
  const peer: Peer = {
    id: msg.peerId,
    ws,
    role: msg.role,
    connectedAt: Date.now()
  };
  peers.set(msg.peerId, peer);

  // Confirma o registro
  ws.send(JSON.stringify({
    type: 'registered',
    peerId: msg.peerId,
    password: msg.password,
    timestamp: Date.now()
  }));

  console.log(`[Signaling] ✓ Peer registrado: ${msg.peerId} (${msg.role})`);
}

/**
 * Conecta um Técnico a um Cliente (via ID e Senha)
 */
function handleConnect(ws: WebSocket, msg: SignalingMessage): void {
  if (!msg.to || !msg.password || !msg.from) {
    sendError(ws, 'Dados de conexão incompletos');
    return;
  }

  // Valida a senha (com rate limiting contra força bruta)
  if (!validatePassword(msg.to, msg.password)) {
    recordFailedAttempt(msg.to);
    sendError(ws, 'ID ou senha inválidos');
    return;
  }

  // Verifica se o peer de destino existe
  const targetPeer = peers.get(msg.to);
  if (!targetPeer) {
    sendError(ws, 'Cliente não está online');
    return;
  }

  // Verifica se o cliente já está conectado a outro técnico
  if (targetPeer.connectedTo) {
    sendError(ws, 'Cliente já está em sessão com outro técnico');
    return;
  }

  // Verifica se o técnico já está registrado
  let technicianPeer = peers.get(msg.from);
  if (!technicianPeer) {
    // Registra o técnico automaticamente
    technicianPeer = {
      id: msg.from,
      ws,
      role: 'technician',
      connectedAt: Date.now()
    };
    peers.set(msg.from, technicianPeer);
  }

  // Estabelece a conexão bidirecional
  technicianPeer.connectedTo = msg.to;
  targetPeer.connectedTo = msg.from;

  // Notifica ambos sobre a conexão bem-sucedida
  ws.send(JSON.stringify({
    type: 'connected',
    peerId: msg.to,
    role: 'client',
    timestamp: Date.now()
  }));

  targetPeer.ws.send(JSON.stringify({
    type: 'connected',
    peerId: msg.from,
    role: 'technician',
    timestamp: Date.now()
  }));

  console.log(`[Signaling] ✓ Conexão estabelecida: ${msg.from} (técnico) <-> ${msg.to} (cliente)`);
}

/**
 * Repassa sinais WebRTC (SDP/ICE) entre peers conectados
 */
function handleSignal(ws: WebSocket, msg: SignalingMessage): void {
  if (!msg.to || !msg.from || !msg.signal) {
    sendError(ws, 'Dados de sinalização incompletos');
    return;
  }

  const targetPeer = peers.get(msg.to);
  if (!targetPeer) {
    sendError(ws, 'Peer de destino não encontrado');
    return;
  }

  // Valida que os peers estão conectados entre si
  const senderPeer = peers.get(msg.from);
  if (!senderPeer || senderPeer.connectedTo !== msg.to) {
    sendError(ws, 'Peers não estão conectados');
    return;
  }

  // Repassa o sinal WebRTC para o peer de destino
  const signalType = msg.signal.type;
  targetPeer.ws.send(JSON.stringify({
    type: 'signal',
    from: msg.from,
    signal: msg.signal,
    timestamp: Date.now()
  }));

  console.log(`[Signaling] 📡 Sinal WebRTC (${signalType}) encaminhado: ${msg.from} → ${msg.to}`);
}

/**
 * Repassa dados de sessão (frames de tela, eventos de mouse/teclado) entre peers conectados
 */
function handleRelay(ws: WebSocket, msg: SignalingMessage): void {
  const senderPeer = Array.from(peers.values()).find(p => p.ws === ws);
  if (!senderPeer || !senderPeer.connectedTo) {
    return;
  }

  const targetPeer = peers.get(senderPeer.connectedTo);
  if (!targetPeer) {
    return;
  }

  targetPeer.ws.send(JSON.stringify({
    type: 'relay',
    from: senderPeer.id,
    payload: msg.payload,
    timestamp: Date.now()
  }));
}

/**
 * Desconecta peers e limpa recursos
 */
function handleDisconnect(ws: WebSocket, msg: SignalingMessage): void {
  const peer = Array.from(peers.values()).find(p => p.ws === ws);
  if (!peer) {
    return;
  }

  // Notifica o peer conectado sobre a desconexão
  if (peer.connectedTo) {
    const connectedPeer = peers.get(peer.connectedTo);
    if (connectedPeer) {
      connectedPeer.ws.send(JSON.stringify({
        type: 'disconnected',
        peerId: peer.id,
        timestamp: Date.now()
      }));
      connectedPeer.connectedTo = undefined;
    }
  }

  // Remove o peer e limpa sessão
  peers.delete(peer.id);
  removeSession(peer.id);

  console.log(`[Signaling] ✗ Peer desconectado: ${peer.id}`);
}

/**
 * Lida com desconexão abrupta do WebSocket
 */
export function handleClose(ws: WebSocket): void {
  const peer = Array.from(peers.values()).find(p => p.ws === ws);
  if (peer) {
    handleDisconnect(ws, { type: 'disconnect' });
  }
}

/**
 * Envia mensagem de erro para o WebSocket
 */
function sendError(ws: WebSocket, error: string): void {
  ws.send(JSON.stringify({
    type: 'error',
    error,
    timestamp: Date.now()
  }));
  console.log(`[Signaling] ⚠️  Erro: ${error}`);
}

/**
 * Retorna estatísticas dos peers conectados
 */
export function getPeerStats(): { total: number; clients: number; technicians: number; activeSessions: number } {
  let clients = 0;
  let technicians = 0;
  let activeSessions = 0;
  
  for (const peer of peers.values()) {
    if (peer.role === 'client') clients++;
    else technicians++;
    if (peer.connectedTo) activeSessions++;
  }
  
  return { 
    total: peers.size, 
    clients, 
    technicians, 
    activeSessions: activeSessions / 2 // Divide por 2 pois cada sessão tem 2 peers
  };
}
