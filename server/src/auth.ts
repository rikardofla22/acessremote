/**
 * auth.ts - Validação de senhas de sessão e proteção contra força bruta
 */

export interface SessionAuth {
  peerId: string;
  password: string;
  createdAt: number;
  failedAttempts: number; // Contador de tentativas falhas
  lastAttempt?: number;   // Timestamp da última tentativa
}

// Armazena senhas temporárias em memória (sem banco de dados)
const activeSessions = new Map<string, SessionAuth>();

// Rate limiting: bloqueia após 3 tentativas falhas por 5 minutos
const MAX_FAILED_ATTEMPTS = 3;
const LOCKOUT_DURATION = 5 * 60 * 1000; // 5 minutos

/**
 * Gera um ID único de 9 dígitos numéricos
 */
export function generatePeerId(): string {
  let id: string;
  do {
    id = Math.floor(100_000_000 + Math.random() * 900_000_000).toString();
  } while (activeSessions.has(id)); // Garante unicidade
  return id;
}

/**
 * Gera uma senha temporária alfanumérica de 6 caracteres
 * Remove caracteres ambíguos: I, O, 0, 1
 */
export function generatePassword(): string {
  const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
  let password = '';
  for (let i = 0; i < 6; i++) {
    password += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  return password;
}

/**
 * Registra uma nova sessão com senha
 */
export function registerSession(peerId: string, password: string): void {
  activeSessions.set(peerId, {
    peerId,
    password,
    createdAt: Date.now(),
    failedAttempts: 0
  });
  console.log(`[Auth] ✓ Sessão registrada: ID=${peerId}, Senha=${password}`);
}

/**
 * Valida se a senha fornecida corresponde ao ID do peer
 * Inclui proteção contra ataques de força bruta
 */
export function validatePassword(peerId: string, password: string): boolean {
  const session = activeSessions.get(peerId);
  if (!session) {
    return false;
  }

  // Verifica se está bloqueado por tentativas falhas
  if (session.failedAttempts >= MAX_FAILED_ATTEMPTS) {
    const timeSinceLastAttempt = Date.now() - (session.lastAttempt || 0);
    if (timeSinceLastAttempt < LOCKOUT_DURATION) {
      console.log(`[Auth] ⚠️  ID ${peerId} bloqueado temporariamente (tentativas falhas: ${session.failedAttempts})`);
      return false;
    } else {
      // Reseta contador após o período de bloqueio
      session.failedAttempts = 0;
    }
  }

  // Valida a senha
  if (session.password === password) {
    // Reseta contador em caso de sucesso
    session.failedAttempts = 0;
    return true;
  }

  return false;
}

/**
 * Registra uma tentativa de autenticação falha
 */
export function recordFailedAttempt(peerId: string): void {
  const session = activeSessions.get(peerId);
  if (session) {
    session.failedAttempts++;
    session.lastAttempt = Date.now();
    console.log(`[Auth] ✗ Tentativa falha para ID ${peerId} (total: ${session.failedAttempts})`);
  }
}

/**
 * Remove uma sessão do registro (quando desconectar)
 */
export function removeSession(peerId: string): void {
  activeSessions.delete(peerId);
  console.log(`[Auth] Sessão removida: ID=${peerId}`);
}

/**
 * Limpa sessões expiradas (mais de 24 horas)
 */
export function cleanExpiredSessions(): void {
  const now = Date.now();
  const maxAge = 24 * 60 * 60 * 1000; // 24 horas
  let cleanedCount = 0;
  
  for (const [peerId, session] of activeSessions.entries()) {
    if (now - session.createdAt > maxAge) {
      activeSessions.delete(peerId);
      cleanedCount++;
    }
  }
  
  if (cleanedCount > 0) {
    console.log(`[Auth] 🧹 ${cleanedCount} sessão(ões) expirada(s) removida(s)`);
  }
}

/**
 * Retorna estatísticas das sessões ativas
 */
export function getSessionStats(): { total: number; clients: number; locked: number } {
  let clients = 0;
  let locked = 0;
  
  for (const session of activeSessions.values()) {
    clients++;
    if (session.failedAttempts >= MAX_FAILED_ATTEMPTS) {
      locked++;
    }
  }
  
  return { total: activeSessions.size, clients, locked };
}
