// ============================================================
// OpenCode GUI - Frontend Application
// ============================================================

class OpenCodeGUI {
  constructor() {
    this.ws = null;
    this.providers = {};
    this.currentProvider = null;
    this.currentModel = null;
    this.currentConversationId = null;
    this.conversations = {};
    this.localMessages = {};
    this.isStreaming = false;
    this.streamingContent = "";

    this.init();
  }

  // ─── Initialization ───────────────────────────────────────
  async init() {
    this.bindElements();
    this.bindEvents();
    this.connectWebSocket();
    await this.loadProviders();
    await this.loadConversations();
    this.newConversation();
    lucide.createIcons();
  }

  bindElements() {
    this.el = {
      sidebar: document.getElementById("sidebar"),
      chatArea: document.getElementById("chat-area"),
      messagesContainer: document.getElementById("messages-container"),
      welcomeScreen: document.getElementById("welcome-screen"),
      messageInput: document.getElementById("message-input"),
      btnSend: document.getElementById("btn-send"),
      btnNewChat: document.getElementById("btn-new-chat"),
      btnModelSelector: document.getElementById("btn-model-selector"),
      modelSelector: document.getElementById("model-selector"),
      modelDropdown: document.getElementById("model-dropdown"),
      currentModelName: document.getElementById("current-model-name"),
      conversationList: document.getElementById("conversation-list"),
      btnToggleSidebar: document.getElementById("btn-toggle-sidebar"),
      btnContext: document.getElementById("btn-context"),
      rightPanel: document.getElementById("right-panel"),
      btnClosePanel: document.getElementById("btn-close-panel"),
      fileTree: document.getElementById("file-tree"),
      btnSettings: document.getElementById("btn-settings"),
      settingsModal: document.getElementById("settings-modal"),
      btnCloseSettings: document.getElementById("btn-close-settings"),
      providerSettings: document.getElementById("provider-settings"),
      systemPrompt: document.getElementById("system-prompt"),
      searchConversations: document.getElementById("search-conversations"),
      btnClearChat: document.getElementById("btn-clear-chat"),
      btnAttach: document.getElementById("btn-attach"),
    };
  }

  bindEvents() {
    // Send message
    this.el.btnSend.addEventListener("click", () => this.sendMessage());
    this.el.messageInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && !e.shiftKey) {
        e.preventDefault();
        this.sendMessage();
      }
    });

    // Auto-resize textarea
    this.el.messageInput.addEventListener("input", () => {
      this.el.messageInput.style.height = "auto";
      this.el.messageInput.style.height =
        Math.min(this.el.messageInput.scrollHeight, 200) + "px";
    });

    // New chat
    this.el.btnNewChat.addEventListener("click", () => this.newConversation());

    // Model selector
    this.el.btnModelSelector.addEventListener("click", (e) => {
      e.stopPropagation();
      this.el.modelSelector.classList.toggle("open");
    });

    document.addEventListener("click", (e) => {
      if (!this.el.modelSelector.contains(e.target)) {
        this.el.modelSelector.classList.remove("open");
      }
    });

    // Sidebar toggle
    this.el.btnToggleSidebar.addEventListener("click", () => {
      this.el.sidebar.classList.toggle("collapsed");
    });

    // Right panel
    this.el.btnContext.addEventListener("click", () => {
      this.el.rightPanel.classList.toggle("hidden");
      if (!this.el.rightPanel.classList.contains("hidden")) {
        this.loadFileTree();
      }
    });
    this.el.btnClosePanel.addEventListener("click", () => {
      this.el.rightPanel.classList.add("hidden");
    });

    // Settings
    this.el.btnSettings.addEventListener("click", () => {
      this.el.settingsModal.classList.remove("hidden");
      this.renderProviderSettings();
    });
    this.el.btnCloseSettings.addEventListener("click", () => {
      this.el.settingsModal.classList.add("hidden");
    });
    this.el.settingsModal.addEventListener("click", (e) => {
      if (e.target === this.el.settingsModal) {
        this.el.settingsModal.classList.add("hidden");
      }
    });

    // Search conversations
    this.el.searchConversations.addEventListener("input", (e) => {
      this.renderConversationList(e.target.value);
    });

    // Clear chat
    this.el.btnClearChat.addEventListener("click", () => {
      if (this.currentConversationId && confirm("¿Eliminar esta conversación?")) {
        this.deleteConversation(this.currentConversationId);
      }
    });

    // Welcome chips
    document.querySelectorAll(".welcome-chip").forEach((chip) => {
      chip.addEventListener("click", () => {
        this.el.messageInput.value = chip.dataset.prompt;
        this.sendMessage();
      });
    });

    // Keyboard shortcuts
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "n") {
        e.preventDefault();
        this.newConversation();
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "k") {
        e.preventDefault();
        this.el.searchConversations.focus();
      }
      if (e.key === "Escape") {
        this.el.settingsModal.classList.add("hidden");
        this.el.modelSelector.classList.remove("open");
      }
    });
  }

  // ─── WebSocket ─────────────────────────────────────────────
  connectWebSocket() {
    const protocol = location.protocol === "https:" ? "wss:" : "ws:";
    this.ws = new WebSocket(`${protocol}//${location.host}`);

    this.ws.onopen = () => {
      console.log("✅ WebSocket connected");
    };

    this.ws.onmessage = (event) => {
      const msg = JSON.parse(event.data);
      this.handleWSMessage(msg);
    };

    this.ws.onclose = () => {
      console.log("❌ WebSocket disconnected. Reconnecting in 2s...");
      setTimeout(() => this.connectWebSocket(), 2000);
    };

    this.ws.onerror = (err) => {
      console.error("WebSocket error:", err);
    };
  }

  handleWSMessage(msg) {
    switch (msg.type) {
      case "stream_start":
        this.isStreaming = true;
        this.streamingContent = "";
        this.addStreamingMessage(msg.model);
        break;

      case "stream_chunk":
        this.streamingContent += msg.chunk;
        this.updateStreamingMessage(this.streamingContent);
        break;

      case "stream_done":
        this.isStreaming = false;
        this.finalizeStreamingMessage(msg.fullResponse, msg);
        this.el.btnSend.disabled = false;
        break;

      case "stream_error":
        this.isStreaming = false;
        this.removeStreamingMessage();
        this.addErrorMessage(msg.error);
        this.el.btnSend.disabled = false;
        break;
    }
  }

  // ─── API Calls ─────────────────────────────────────────────
  async loadProviders() {
    try {
      const res = await fetch("/api/providers");
      this.providers = await res.json();
      this.renderModelDropdown();

      // Auto-select first connected provider
      for (const [id, provider] of Object.entries(this.providers)) {
        if (provider.connected && provider.models?.length) {
          this.selectModel(id, provider.models[0].id, provider.models[0].name);
          return;
        }
      }

      // If none connected, select first available
      const first = Object.entries(this.providers)[0];
      if (first) {
        const [id, provider] = first;
        this.selectModel(id, provider.models[0].id, provider.models[0].name);
      }
    } catch (err) {
      console.error("Failed to load providers:", err);
    }
  }

  async loadConversations() {
    try {
      const res = await fetch("/api/conversations");
      const list = await res.json();
      this.conversations = {};
      for (const conv of list) {
        this.conversations[conv.id] = conv;
      }
      this.renderConversationList();
    } catch (err) {
      console.error("Failed to load conversations:", err);
    }
  }

  async loadConversation(id) {
    try {
      const res = await fetch(`/api/conversations/${id}`);
      const conv = await res.json();
      this.currentConversationId = id;
      this.localMessages[id] = conv.messages || [];
      this.renderMessages();
      this.renderConversationList();
    } catch (err) {
      console.error("Failed to load conversation:", err);
    }
  }

  async deleteConversation(id) {
    try {
      await fetch(`/api/conversations/${id}`, { method: "DELETE" });
      delete this.conversations[id];
      delete this.localMessages[id];
      if (this.currentConversationId === id) {
        this.newConversation();
      }
      this.renderConversationList();
    } catch (err) {
      console.error("Failed to delete conversation:", err);
    }
  }

  async loadFileTree() {
    try {
      const res = await fetch("/api/files");
      const tree = await res.json();
      this.renderFileTree(tree, this.el.fileTree);
    } catch (err) {
      console.error("Failed to load file tree:", err);
    }
  }

  async saveApiKey(provider, key) {
    try {
      const res = await fetch("/api/credentials", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ provider, key }),
      });
      if (res.ok) {
        this.showToast("API key guardada correctamente", "success");
        await this.loadProviders();
        this.renderProviderSettings();
      }
    } catch (err) {
      this.showToast("Error al guardar la API key", "error");
    }
  }

  // ─── Message Handling ──────────────────────────────────────
  sendMessage() {
    const content = this.el.messageInput.value.trim();
    if (!content || this.isStreaming) return;

    if (!this.currentProvider || !this.currentModel) {
      this.showToast("Selecciona un modelo primero", "error");
      return;
    }

    // Create conversation if needed
    if (!this.currentConversationId) {
      this.currentConversationId = "conv_" + Date.now();
      this.localMessages[this.currentConversationId] = [];
      this.conversations[this.currentConversationId] = {
        id: this.currentConversationId,
        title: content.slice(0, 60),
        updatedAt: Date.now(),
      };
    }

    // Add user message locally
    this.localMessages[this.currentConversationId].push({
      role: "user",
      content,
      timestamp: Date.now(),
    });

    // Hide welcome, show messages
    this.el.welcomeScreen.classList.add("hidden");
    this.renderMessages();
    this.el.btnSend.disabled = true;

    // Send via WebSocket
    this.ws.send(
      JSON.stringify({
        type: "chat",
        conversationId: this.currentConversationId,
        content,
        provider: this.currentProvider,
        model: this.currentModel,
        systemPrompt: this.el.systemPrompt.value.trim(),
      })
    );

    // Clear input
    this.el.messageInput.value = "";
    this.el.messageInput.style.height = "auto";
    this.renderConversationList();
  }

  newConversation() {
    this.currentConversationId = null;
    this.el.welcomeScreen.classList.remove("hidden");
    this.el.messagesContainer.innerHTML = "";
    this.el.messageInput.value = "";
    this.el.messageInput.focus();
    this.renderConversationList();
  }

  // ─── Rendering ─────────────────────────────────────────────
  renderMessages() {
    const messages = this.localMessages[this.currentConversationId] || [];
    this.el.messagesContainer.innerHTML = "";

    for (const msg of messages) {
      if (msg.role === "user") {
        this.addUserMessage(msg.content);
      } else if (msg.role === "assistant") {
        this.addAssistantMessage(msg.content, msg.model);
      }
    }

    this.scrollToBottom();
  }

  addUserMessage(content) {
    const div = document.createElement("div");
    div.className = "message message-user";
    div.innerHTML = `
      <div class="message-header">
        <div class="message-avatar"><i data-lucide="user"></i></div>
        <span class="message-sender">Tú</span>
      </div>
      <div class="message-body">${this.escapeHtml(content)}</div>
    `;
    this.el.messagesContainer.appendChild(div);
    lucide.createIcons({ nodes: [div] });
    this.scrollToBottom();
  }

  addStreamingMessage(model) {
    const div = document.createElement("div");
    div.className = "message message-assistant";
    div.id = "streaming-message";
    div.innerHTML = `
      <div class="message-header">
        <div class="message-avatar"><i data-lucide="sparkles"></i></div>
        <span class="message-sender">OpenCode</span>
        <span class="message-model-badge">${model || ""}</span>
      </div>
      <div class="message-body">
        <div class="streaming-dots"><span></span><span></span><span></span></div>
      </div>
    `;
    this.el.messagesContainer.appendChild(div);
    lucide.createIcons({ nodes: [div] });
    this.scrollToBottom();
  }

  updateStreamingMessage(content) {
    const div = document.getElementById("streaming-message");
    if (!div) return;
    const body = div.querySelector(".message-body");
    body.innerHTML = this.renderMarkdown(content) + '<span class="streaming-cursor"></span>';
    this.scrollToBottom();
  }

  finalizeStreamingMessage(content, msg) {
    const div = document.getElementById("streaming-message");
    if (!div) return;
    div.removeAttribute("id");
    const body = div.querySelector(".message-body");
    body.innerHTML = this.renderMarkdown(content);
    this.addCopyButtons(body);

    // Update local messages
    if (this.localMessages[this.currentConversationId]) {
      this.localMessages[this.currentConversationId].push({
        role: "assistant",
        content,
        timestamp: Date.now(),
        model: this.currentModel,
      });
    }

    this.loadConversations();
    this.scrollToBottom();
  }

  removeStreamingMessage() {
    const div = document.getElementById("streaming-message");
    if (div) div.remove();
  }

  addAssistantMessage(content, model) {
    const div = document.createElement("div");
    div.className = "message message-assistant";
    div.innerHTML = `
      <div class="message-header">
        <div class="message-avatar"><i data-lucide="sparkles"></i></div>
        <span class="message-sender">OpenCode</span>
        ${model ? `<span class="message-model-badge">${model}</span>` : ""}
      </div>
      <div class="message-body">${this.renderMarkdown(content)}</div>
    `;
    this.el.messagesContainer.appendChild(div);
    this.addCopyButtons(div.querySelector(".message-body"));
    lucide.createIcons({ nodes: [div] });
  }

  addErrorMessage(error) {
    const div = document.createElement("div");
    div.className = "message-error";
    div.innerHTML = `
      <i data-lucide="alert-circle"></i>
      <span>${this.escapeHtml(error)}</span>
    `;
    this.el.messagesContainer.appendChild(div);
    lucide.createIcons({ nodes: [div] });
    this.scrollToBottom();
  }

  // ─── Model Dropdown ────────────────────────────────────────
  renderModelDropdown() {
    this.el.modelDropdown.innerHTML = "";

    for (const [providerId, provider] of Object.entries(this.providers)) {
      const group = document.createElement("div");
      group.className = "model-dropdown-group";

      group.innerHTML = `
        <div class="model-dropdown-label">
          <span class="provider-dot" style="background:${provider.color}"></span>
          ${provider.name}
          ${!provider.connected ? '<span style="color:var(--warning);margin-left:auto;font-size:10px">⚠ Sin API key</span>' : ""}
        </div>
      `;

      for (const model of provider.models) {
        const item = document.createElement("div");
        item.className = "model-dropdown-item";
        if (this.currentProvider === providerId && this.currentModel === model.id) {
          item.classList.add("selected");
        }
        item.innerHTML = `
          <div>
            <div class="model-dropdown-item-name">${model.name}</div>
            <div class="model-dropdown-item-desc">${model.description}</div>
          </div>
          ${!provider.connected ? '<span class="not-connected"><i data-lucide="lock" style="width:10px;height:10px"></i></span>' : ""}
        `;
        item.addEventListener("click", () => {
          if (!provider.connected) {
            this.el.modelSelector.classList.remove("open");
            this.el.settingsModal.classList.remove("hidden");
            this.renderProviderSettings();
            return;
          }
          this.selectModel(providerId, model.id, model.name);
          this.el.modelSelector.classList.remove("open");
        });
        group.appendChild(item);
      }

      this.el.modelDropdown.appendChild(group);
    }

    lucide.createIcons({ nodes: [this.el.modelDropdown] });
  }

  selectModel(providerId, modelId, modelName) {
    this.currentProvider = providerId;
    this.currentModel = modelId;
    this.el.currentModelName.textContent = modelName;

    // Update icon color
    const icon = this.el.btnModelSelector.querySelector(".model-icon");
    if (icon && this.providers[providerId]) {
      icon.style.color = this.providers[providerId].color;
    }

    this.renderModelDropdown();
  }

  // ─── Conversation List ─────────────────────────────────────
  renderConversationList(filter = "") {
    this.el.conversationList.innerHTML = "";

    const entries = Object.entries(this.conversations)
      .filter(([_, conv]) => {
        if (!filter) return true;
        return (conv.title || "").toLowerCase().includes(filter.toLowerCase());
      })
      .sort((a, b) => (b[1].updatedAt || 0) - (a[1].updatedAt || 0));

    if (entries.length === 0) {
      this.el.conversationList.innerHTML = `
        <div style="padding:20px;text-align:center;color:var(--text-muted);font-size:13px">
          ${filter ? "Sin resultados" : "No hay conversaciones"}
        </div>
      `;
      return;
    }

    for (const [id, conv] of entries) {
      const item = document.createElement("div");
      item.className = `conv-item${id === this.currentConversationId ? " active" : ""}`;
      item.innerHTML = `
        <div class="conv-item-icon"><i data-lucide="message-square"></i></div>
        <div class="conv-item-text">
          <div class="conv-item-title">${this.escapeHtml(conv.title || "Nueva conversación")}</div>
          <div class="conv-item-meta">${this.formatTime(conv.updatedAt)}</div>
        </div>
        <button class="conv-item-delete" title="Eliminar">
          <i data-lucide="trash-2" style="width:14px;height:14px"></i>
        </button>
      `;

      item.querySelector(".conv-item-text").addEventListener("click", () => {
        this.loadConversation(id);
        this.el.welcomeScreen.classList.add("hidden");
      });

      item.querySelector(".conv-item-delete").addEventListener("click", (e) => {
        e.stopPropagation();
        this.deleteConversation(id);
      });

      this.el.conversationList.appendChild(item);
    }

    lucide.createIcons({ nodes: [this.el.conversationList] });
  }

  // ─── File Tree ─────────────────────────────────────────────
  renderFileTree(items, container) {
    container.innerHTML = "";
    for (const item of items) {
      if (item.type === "directory") {
        const dirEl = document.createElement("div");
        const toggle = document.createElement("div");
        toggle.className = "tree-item";
        toggle.innerHTML = `
          <i data-lucide="folder" class="dir-icon"></i>
          <span>${item.name}</span>
        `;
        const children = document.createElement("div");
        children.className = "tree-children collapsed";

        toggle.addEventListener("click", () => {
          children.classList.toggle("collapsed");
          const icon = toggle.querySelector("svg");
          if (icon) {
            const isClosed = children.classList.contains("collapsed");
            toggle.innerHTML = `
              <i data-lucide="${isClosed ? "folder" : "folder-open"}" class="dir-icon"></i>
              <span>${item.name}</span>
            `;
            lucide.createIcons({ nodes: [toggle] });
          }
        });

        dirEl.appendChild(toggle);
        dirEl.appendChild(children);

        if (item.children?.length) {
          this.renderFileTree(item.children, children);
        }
        container.appendChild(dirEl);
      } else {
        const fileEl = document.createElement("div");
        fileEl.className = "tree-item";
        fileEl.innerHTML = `
          <i data-lucide="file" class="file-icon"></i>
          <span>${item.name}</span>
        `;
        fileEl.addEventListener("click", () => {
          const mention = `\n\`${item.path}\`\n`;
          this.el.messageInput.value += mention;
          this.el.messageInput.focus();
        });
        container.appendChild(fileEl);
      }
    }
    lucide.createIcons({ nodes: [container] });
  }

  // ─── Provider Settings ─────────────────────────────────────
  renderProviderSettings() {
    this.el.providerSettings.innerHTML = "";

    for (const [id, provider] of Object.entries(this.providers)) {
      const card = document.createElement("div");
      card.className = "provider-card";

      if (provider.connected) {
        card.innerHTML = `
          <span class="provider-card-dot" style="background:${provider.color}"></span>
          <span class="provider-card-name">${provider.name}</span>
          <span class="status-connected">
            <i data-lucide="check-circle" style="width:14px;height:14px"></i>
            Conectado
          </span>
        `;
      } else {
        card.innerHTML = `
          <span class="provider-card-dot" style="background:${provider.color}"></span>
          <span class="provider-card-name">${provider.name}</span>
          <input type="password" placeholder="API Key..." id="key-${id}" />
          <button class="btn-save-key" data-provider="${id}">Guardar</button>
        `;
        card.querySelector(".btn-save-key").addEventListener("click", () => {
          const input = card.querySelector("input");
          if (input.value.trim()) {
            this.saveApiKey(id, input.value.trim());
          }
        });
      }
      this.el.providerSettings.appendChild(card);
    }

    lucide.createIcons({ nodes: [this.el.providerSettings] });
  }

  // ─── Markdown Rendering ────────────────────────────────────
  renderMarkdown(text) {
    if (!text) return "";

    // Configure marked
    marked.setOptions({
      highlight: function (code, lang) {
        if (lang && hljs.getLanguage(lang)) {
          try {
            return hljs.highlight(code, { language: lang }).value;
          } catch {}
        }
        return hljs.highlightAuto(code).value;
      },
      breaks: true,
      gfm: true,
    });

    let html = marked.parse(text);

    // Add code block headers with copy buttons
    html = html.replace(
      /<pre><code class="language-(\w+)">/g,
      `<pre><div class="code-header"><span>$1</span><button class="code-copy-btn" onclick="app.copyCode(this)"><i data-lucide="copy" style="width:12px;height:12px"></i> Copiar</button></div><code class="language-$1 hljs">`
    );

    // For code blocks without language
    html = html.replace(
      /<pre><code(?! class)>/g,
      `<pre><div class="code-header"><span>código</span><button class="code-copy-btn" onclick="app.copyCode(this)"><i data-lucide="copy" style="width:12px;height:12px"></i> Copiar</button></div><code class="hljs">`
    );

    return html;
  }

  addCopyButtons(container) {
    if (!container) return;
    lucide.createIcons({ nodes: [container] });
  }

  copyCode(btn) {
    const pre = btn.closest("pre");
    const code = pre.querySelector("code");
    const text = code.textContent;

    navigator.clipboard.writeText(text).then(() => {
      btn.innerHTML = '<i data-lucide="check" style="width:12px;height:12px"></i> Copiado';
      btn.classList.add("copied");
      lucide.createIcons({ nodes: [btn] });
      setTimeout(() => {
        btn.innerHTML =
          '<i data-lucide="copy" style="width:12px;height:12px"></i> Copiar';
        btn.classList.remove("copied");
        lucide.createIcons({ nodes: [btn] });
      }, 2000);
    });
  }

  // ─── Utilities ─────────────────────────────────────────────
  escapeHtml(text) {
    const div = document.createElement("div");
    div.textContent = text;
    return div.innerHTML;
  }

  scrollToBottom() {
    requestAnimationFrame(() => {
      this.el.chatArea.scrollTop = this.el.chatArea.scrollHeight;
    });
  }

  formatTime(ts) {
    if (!ts) return "";
    const date = new Date(ts);
    const now = new Date();
    const diff = now - date;

    if (diff < 60000) return "Ahora";
    if (diff < 3600000) return `Hace ${Math.floor(diff / 60000)} min`;
    if (diff < 86400000) return `Hace ${Math.floor(diff / 3600000)} h`;
    return date.toLocaleDateString("es", { day: "numeric", month: "short" });
  }

  showToast(message, type = "info") {
    let container = document.querySelector(".toast-container");
    if (!container) {
      container = document.createElement("div");
      container.className = "toast-container";
      document.body.appendChild(container);
    }

    const toast = document.createElement("div");
    toast.className = `toast ${type}`;
    toast.textContent = message;
    container.appendChild(toast);

    setTimeout(() => {
      toast.style.opacity = "0";
      toast.style.transform = "translateY(10px)";
      setTimeout(() => toast.remove(), 200);
    }, 3000);
  }
}

// ─── Initialize App ──────────────────────────────────────────
const app = new OpenCodeGUI();
