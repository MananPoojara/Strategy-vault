import { betterAuth } from 'better-auth';
import pg from 'pg';

for (const key of ['DATABASE_URL', 'BETTER_AUTH_SECRET', 'VAULT_PUBLIC_URL', 'VAULT_INTERNAL_TOKEN']) {
  if (!process.env[key]) throw new Error(`Missing configuration: ${key}`);
}
export const publicURL = new URL(process.env.VAULT_PUBLIC_URL).origin;
export const allowedOrigins = new Set([publicURL, ...(process.env.VAULT_ALLOWED_ORIGINS || '').split(',').filter(Boolean)]);
// Q520 (user follow-up 8): on 1 Dec 03:45-03:55 UTC (09:15-09:25 IST) postgres checkpoints of 44-61 buffers took 4.4-6.1 s (host IO/memory stall),
// so new connections exceeded the old 5 s connect timeout and PUT /api/app/settings failed 10x ('Connection terminated due to connection timeout').
// Longer connect/query timeouts, TCP keep-alive (dead idle sockets are detected), and an error handler so an idle-client error cannot crash the process.
export const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL, max: 8, connectionTimeoutMillis: 15000, query_timeout: 20000, idleTimeoutMillis: 30000, keepAlive: true });
pool.on('error', error => console.error('postgres pool idle client error:', error.message));
export const auth = betterAuth({
  appName: 'Strategy Vault',
  baseURL: publicURL,
  secret: process.env.BETTER_AUTH_SECRET,
  trustedOrigins: [...allowedOrigins],
  database: pool,
  emailAndPassword: { enabled: true, minPasswordLength: 3, maxPasswordLength: 128, autoSignIn: false },
  user: { additionalFields: { role: { type: 'string', required: true, defaultValue: 'researcher', input: false } } },
  session: { expiresIn: 86400 * 7, updateAge: 86400, cookieCache: { enabled: false } },
  rateLimit: { enabled: true, window: 60, max: 40, customRules: { '/sign-in/email': { window: 60, max: 10 } } },
  advanced: { ipAddress: { ipAddressHeaders: ['x-vault-client-ip'] }, cookiePrefix: 'strategy-vault', useSecureCookies: publicURL.startsWith('https:') },
});
