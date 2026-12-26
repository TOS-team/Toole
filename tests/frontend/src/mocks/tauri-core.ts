// stub de invoke() pour les tests : je remplace le pont Tauri par une table
// de réponses pilotable par les tests
//
// chaque test peut enregistrer une réponse pour une commande précise puis
// vérifier la liste des commandes réellement appelées

type Command = string;

const responses = new Map<Command, unknown>();
const calls: Command[] = [];
const args: { cmd: Command; args?: Record<string, unknown> }[] = [];

// je fournis une réponse pour une commande donnée (appelée par le code UI)
export function mockReply(cmd: Command, value: unknown) {
  responses.set(cmd, value);
}

export function calledCommands(): Command[] {
  return [...calls];
}

// je rends les arguments du dernier appel d'une commande
export function lastArgs(cmd: Command): Record<string, unknown> | undefined {
  return args.filter((c) => c.cmd === cmd).at(-1)?.args;
}

export function resetMock() {
  args.length = 0;
  responses.clear();
  calls.length = 0;
}

export async function invoke<T>(cmd: Command, payload?: Record<string, unknown>): Promise<T> {
  calls.push(cmd);
  args.push({ cmd, args: payload });
  if (!responses.has(cmd)) {
    throw new Error(`commande non mockee: ${cmd}`);
  }
  return responses.get(cmd) as T;
}