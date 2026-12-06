// ============================================================
// OpenCode GUI - Server Backend
// Interfaz gráfica estilo Antigravity para OpenCode
// ============================================================

const express = require("express");
const http = require("http");
const { WebSocketServer } = require("ws");
const { execSync, spawn } = require("child_process");
const path = require("path");
const fs = require("fs");
const os = require("os");

const app = express();
const server = http.createServer(app);
const wss = new WebSocketServer({ server });

const PORT = process.env.PORT || 3333;

// ─── Credentials Management ─────────────────────────────────
function loadCredentials() {
  const creds = {};

  // 1. Try opencode auth export
  try {
    const raw = execSync("opencode auth export 2>/dev/null", {
      encoding: "utf-8",
      timeout: 5000,
    });
    const parsed = JSON.parse(raw);
    if (parsed) Object.assign(creds, parsed);
  } catch {}

  // 2. Override with env vars
  if (process.env.GOOGLE_GENERATIVE_AI_API_KEY)
    creds.google = {
      type: "api",
      key: process.env.GOOGLE_GENERATIVE_AI_API_KEY,
    };
  if (process.env.GOOGLE_API_KEY)
    creds.google = { type: "api", key: process.env.GOOGLE_API_KEY };
  if (process.env.GROQ_API_KEY)
    creds.groq = { type: "api", key: process.env.GROQ_API_KEY };
  if (process.env.CEREBRAS_API_KEY)
    creds.cerebras = { type: "api", key: process.env.CEREBRAS_API_KEY };
  if (process.env.XAI_API_KEY)
    creds.xai = { type: "api", key: process.env.XAI_API_KEY };
  if (process.env.OPENROUTER_API_KEY)
    creds.openrouter = { type: "api", key: process.env.OPENROUTER_API_KEY };
  if (process.env.ANTHROPIC_API_KEY)
    creds.anthropic = { type: "api", key: process.env.ANTHROPIC_API_KEY };
  if (process.env.OPENAI_API_KEY)
    creds.openai = { type: "api", key: process.env.OPENAI_API_KEY };

  return creds;
}

let credentials = loadCredentials();

// ─── Provider Definitions ────────────────────────────────────
const PROVIDERS = {
  google: {
    name: "Google Gemini",
    icon: "sparkles",
    color: "#4285f4",
    models: [
      {
        id: "gemini-2.5-flash",
        name: "Gemini 2.5 Flash",
        description: "Rápido y eficiente",
      },
      {
        id: "gemini-2.5-pro",
        name: "Gemini 2.5 Pro",
        description: "Máxima calidad",
      },
      {
        id: "gemini-2.0-flash",
        name: "Gemini 2.0 Flash",
        description: "Rápido",
      },
    ],
  },
  groq: {
    name: "Groq",
    icon: "zap",
    color: "#f55036",
    models: [
      {
        id: "llama-3.3-70b-versatile",
        name: "Llama 3.3 70B",
        description: "Versátil y potente",
      },
      {
        id: "llama-3.1-8b-instant",
        name: "Llama 3.1 8B",
        description: "Ultra rápido",
      },
      {
        id: "gemma2-9b-it",
        name: "Gemma 2 9B",
        description: "Google Gemma",
      },
      {
        id: "mixtral-8x7b-32768",
        name: "Mixtral 8x7B",
        description: "Mistral MoE",
      },
      {
        id: "meta-llama/llama-4-scout-17b-16e-instruct",
        name: "Llama 4 Scout 17B",
        description: "Nuevo Llama 4",
      },
    ],
  },
  cerebras: {
    name: "Cerebras",
    icon: "cpu",
    color: "#ff6b35",
    models: [
      {
        id: "llama-3.3-70b",
        name: "Llama 3.3 70B",
        description: "Inferencia rápida",
      },
      {
        id: "llama-3.1-8b",
        name: "Llama 3.1 8B",
        description: "Compacto y rápido",
      },
    ],
  },
  xai: {
    name: "xAI (Grok)",
    icon: "bot",
    color: "#1da1f2",
    models: [
      {
        id: "grok-3-mini",
        name: "Grok 3 Mini",
        description: "Ligero y rápido",
      },
      { id: "grok-2", name: "Grok 2", description: "Modelo completo" },
    ],
  },
  openrouter: {
    name: "OpenRouter",
    icon: "globe",
    color: "#9333ea",
    models: [
      {
        id: "google/gemini-2.5-flash-preview",
        name: "Gemini 2.5 Flash (OR)",
        description: "Via OpenRouter",
      },
      {
        id: "meta-llama/llama-3.3-70b-instruct:free",
        name: "Llama 3.3 70B Free",
        description: "Gratuito",
      },
      {
        id: "deepseek/deepseek-chat-v3-0324:free",
        name: "DeepSeek V3 Free",
        description: "Gratuito",
      },
      {
        id: "qwen/qwen3-235b-a22b:free",
        name: "Qwen 3 235B Free",
        description: "Gratuito",
      },
    ],
  },
};

// ─── Conversations Store ─────────────────────────────────────
const DATA_DIR = path.join(os.homedir(), ".local", "share", "opencode-gui");
const CONV_FILE = path.join(DATA_DIR, "conversations.json");

function ensureDataDir() {
  if (!fs.existsSync(DATA_DIR)) fs.mkdirSync(DATA_DIR, { recursive: true });
}

function loadConversations() {
  ensureDataDir();
  try {
    return JSON.parse(fs.readFileSync(CONV_FILE, "utf-8"));
  } catch {
    return {};
  }
}

function saveConversations(convs) {
  ensureDataDir();
  fs.writeFileSync(CONV_FILE, JSON.stringify(convs, null, 2));
}

let conversations = loadConversations();

// ─── Streaming LLM Calls ─────────────────────────────────────

async function streamGemini(apiKey, model, messages, onChunk, onDone, onError) {
  const url = `https://generativelanguage.googleapis.com/v1beta/models/${model}:streamGenerateContent?alt=sse&key=${apiKey}`;

  const contents = messages.map((m) => ({
    role: m.role === "assistant" ? "model" : "user",
    parts: [{ text: m.content }],
  }));

  try {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        contents,
        generationConfig: {
          temperature: 0.7,
          maxOutputTokens: 16384,
        },
      }),
    });

    if (!res.ok) {
      const errText = await res.text();
      onError(`Google API error ${res.status}: ${errText}`);
      return;
    }

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buffer = "";

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      buffer += decoder.decode(value, { stream: true });

      const lines = buffer.split("\n");
      buffer = lines.pop() || "";

      for (const line of lines) {
        if (line.startsWith("data: ")) {
          const jsonStr = line.slice(6).trim();
          if (jsonStr === "[DONE]") continue;
          try {
            const data = JSON.parse(jsonStr);
            const text =
              data?.candidates?.[0]?.content?.parts?.[0]?.text || "";
            if (text) onChunk(text);
          } catch {}
        }
      }
    }
    onDone();
  } catch (err) {
    onError(err.message);
  }
}

async function streamOpenAICompatible(
  baseUrl,
  apiKey,
  model,
  messages,
  onChunk,
  onDone,
  onError
) {
  try {
    const res = await fetch(`${baseUrl}/chat/completions`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${apiKey}`,
      },
      body: JSON.stringify({
        model,
        messages: messages.map((m) => ({
          role: m.role,
          content: m.content,
        })),
        stream: true,
        temperature: 0.7,
        max_tokens: 16384,
      }),
    });

    if (!res.ok) {
      const errText = await res.text();
      onError(`API error ${res.status}: ${errText}`);
      return;
    }

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buffer = "";

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      buffer += decoder.decode(value, { stream: true });

      const lines = buffer.split("\n");
      buffer = lines.pop() || "";

      for (const line of lines) {
        const trimmed = line.trim();
        if (trimmed.startsWith("data: ")) {
          const jsonStr = trimmed.slice(6);
          if (jsonStr === "[DONE]") continue;
          try {
            const data = JSON.parse(jsonStr);
            const text = data?.choices?.[0]?.delta?.content || "";
            if (text) onChunk(text);
          } catch {}
        }
      }
    }
    onDone();
  } catch (err) {
    onError(err.message);
  }
}

const PROVIDER_URLS = {
  groq: "https://api.groq.com/openai/v1",
  cerebras: "https://api.cerebras.ai/v1",
  xai: "https://api.x.ai/v1",
  openrouter: "https://openrouter.ai/api/v1",
  openai: "https://api.openai.com/v1",
  anthropic: "https://api.anthropic.com/v1",
};

function streamChat(provider, model, messages, onChunk, onDone, onError) {
  const cred = credentials[provider];
  if (!cred?.key) {
    onError(
      `No hay API key configurada para ${provider}. Usa "opencode auth login ${provider}" o configura la variable de entorno.`
    );
    return;
  }

  if (provider === "google") {
    return streamGemini(cred.key, model, messages, onChunk, onDone, onError);
  }

  const baseUrl = PROVIDER_URLS[provider];
  if (!baseUrl) {
    onError(`Proveedor desconocido: ${provider}`);
    return;
  }

  return streamOpenAICompatible(
    baseUrl,
    cred.key,
    model,
    messages,
    onChunk,
    onDone,
    onError
  );
}

// ─── File Tree ───────────────────────────────────────────────

function getFileTree(dir, depth = 0, maxDepth = 3) {
  if (depth > maxDepth) return [];
  const items = [];
  try {
    const entries = fs.readdirSync(dir, { withFileTypes: true });
    for (const entry of entries) {
      if (entry.name.startsWith(".") || entry.name === "node_modules")
        continue;
      const fullPath = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        items.push({
          name: entry.name,
          type: "directory",
          path: fullPath,
          children: getFileTree(fullPath, depth + 1, maxDepth),
        });
      } else {
        items.push({
          name: entry.name,
          type: "file",
          path: fullPath,
          ext: path.extname(entry.name).slice(1),
        });
      }
    }
  } catch {}
  return items.sort((a, b) => {
    if (a.type !== b.type) return a.type === "directory" ? -1 : 1;
    return a.name.localeCompare(b.name);
  });
}

// ─── Static Files ────────────────────────────────────────────
app.use(express.static(path.join(__dirname, "public")));
app.use(express.json());

// ─── REST API ────────────────────────────────────────────────

app.get("/api/providers", (req, res) => {
  const available = {};
  for (const [id, provider] of Object.entries(PROVIDERS)) {
    available[id] = {
      ...provider,
      connected: !!credentials[id]?.key,
    };
  }
  res.json(available);
});

app.get("/api/conversations", (req, res) => {
  const list = Object.entries(conversations)
    .map(([id, conv]) => ({
      id,
      title: conv.title || "Nueva conversación",
      updatedAt: conv.updatedAt,
      messageCount: conv.messages?.length || 0,
    }))
    .sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
  res.json(list);
});

app.get("/api/conversations/:id", (req, res) => {
  const conv = conversations[req.params.id];
  if (!conv) return res.status(404).json({ error: "Not found" });
  res.json(conv);
});

app.delete("/api/conversations/:id", (req, res) => {
  delete conversations[req.params.id];
  saveConversations(conversations);
  res.json({ ok: true });
});

app.get("/api/files", (req, res) => {
  const dir = req.query.dir || process.cwd();
  res.json(getFileTree(dir));
});

app.get("/api/file", (req, res) => {
  const filePath = req.query.path;
  if (!filePath) return res.status(400).json({ error: "path required" });
  try {
    const content = fs.readFileSync(filePath, "utf-8");
    const stat = fs.statSync(filePath);
    res.json({
      content: content.slice(0, 100000),
      size: stat.size,
      ext: path.extname(filePath).slice(1),
    });
  } catch (err) {
    res.status(404).json({ error: err.message });
  }
});

app.post("/api/credentials", (req, res) => {
  const { provider, key } = req.body;
  if (!provider || !key)
    return res.status(400).json({ error: "provider and key required" });
  credentials[provider] = { type: "api", key };

  // Also try to import into opencode
  try {
    const importData = JSON.stringify({ [provider]: { type: "api", key } });
    execSync(`echo '${importData}' | opencode auth import 2>/dev/null`, {
      timeout: 5000,
    });
  } catch {}

  res.json({ ok: true });
});

app.post("/api/reload-credentials", (req, res) => {
  credentials = loadCredentials();
  res.json({ ok: true, count: Object.keys(credentials).length });
});

// ─── WebSocket Handler ───────────────────────────────────────

wss.on("connection", (ws) => {
  console.log("🔌 Cliente conectado");

  ws.on("message", async (raw) => {
    let msg;
    try {
      msg = JSON.parse(raw);
    } catch {
      return;
    }

    if (msg.type === "chat") {
      const { conversationId, content, provider, model, systemPrompt } = msg;

      // Get or create conversation
      if (!conversations[conversationId]) {
        conversations[conversationId] = {
          title: content.slice(0, 60),
          messages: [],
          createdAt: Date.now(),
          updatedAt: Date.now(),
          provider,
          model,
        };
      }

      const conv = conversations[conversationId];
      conv.messages.push({ role: "user", content, timestamp: Date.now() });
      conv.updatedAt = Date.now();

      // Build messages array with optional system prompt
      const apiMessages = [];
      if (systemPrompt) {
        apiMessages.push({ role: "user", content: `[System]: ${systemPrompt}` });
        apiMessages.push({ role: "assistant", content: "Entendido." });
      }
      // Include conversation history (last 20 messages for context window)
      const historySlice = conv.messages.slice(-20);
      apiMessages.push(...historySlice);

      let fullResponse = "";

      ws.send(
        JSON.stringify({
          type: "stream_start",
          conversationId,
          provider,
          model,
        })
      );

      await streamChat(
        provider,
        model,
        apiMessages,
        // onChunk
        (chunk) => {
          fullResponse += chunk;
          ws.send(
            JSON.stringify({ type: "stream_chunk", conversationId, chunk })
          );
        },
        // onDone
        () => {
          conv.messages.push({
            role: "assistant",
            content: fullResponse,
            timestamp: Date.now(),
            provider,
            model,
          });
          conv.updatedAt = Date.now();
          saveConversations(conversations);
          ws.send(
            JSON.stringify({
              type: "stream_done",
              conversationId,
              fullResponse,
            })
          );
        },
        // onError
        (error) => {
          ws.send(
            JSON.stringify({ type: "stream_error", conversationId, error })
          );
        }
      );
    }
  });

  ws.on("close", () => {
    console.log("🔌 Cliente desconectado");
  });
});

// ─── Start Server ────────────────────────────────────────────

server.listen(PORT, () => {
  const providerCount = Object.keys(credentials).length;
  console.log("");
  console.log("  ╔══════════════════════════════════════════════╗");
  console.log("  ║         OpenCode GUI - Antigravity Style     ║");
  console.log("  ╠══════════════════════════════════════════════╣");
  console.log(`  ║  🌐 http://localhost:${PORT}                    ║`);
  console.log(`  ║  🔑 ${providerCount} proveedor(es) configurado(s)          ║`);
  console.log("  ╚══════════════════════════════════════════════╝");
  console.log("");
  if (providerCount === 0) {
    console.log(
      '  ⚠️  No hay credenciales. Configúralas desde la UI o con "opencode auth login"'
    );
    console.log("");
  }
});
