// Retry a database operation on transient connection failures (never on validation or SQL errors). delays in ms.
export const isTransientDbError = error => /connection (terminated|timeout)|timeout exceeded|ECONNRESET|ECONNREFUSED|EPIPE|ETIMEDOUT|terminating connection|Client has encountered a connection error/i.test(String(error?.message || error)) || ['ECONNRESET', 'ECONNREFUSED', 'EPIPE', 'ETIMEDOUT', '57P01', '57P03', '08006', '08001', '08003'].includes(error?.code);
export async function retryDb(operation, delays = [300, 900, 2000]) {
  for (let attempt = 0; ; attempt++) {
    try { return await operation(); }
    catch (error) {
      if (!isTransientDbError(error) || attempt >= delays.length) throw error;
      await new Promise(resolve => setTimeout(resolve, delays[attempt]));
    }
  }
}
