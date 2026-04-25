<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { InstalledGame } from "../types";

const props = defineProps<{ visible: boolean }>();
const emit = defineEmits<{
  (e: "close"): void;
  (e: "added"): void;
}>();

const games = ref<InstalledGame[]>([]);
const selected = ref<Set<string>>(new Set());
const searchQuery = ref("");
const scanning = ref(false);
const adding = ref(false);
const scanError = ref<string | null>(null);

const filteredGames = computed(() => {
  const q = searchQuery.value.toLowerCase().trim();
  if (!q) return games.value;
  return games.value.filter((g) => g.name.toLowerCase().includes(q));
});

const allSelected = computed(() => {
  if (filteredGames.value.length === 0) return false;
  return filteredGames.value.every((g) => selected.value.has(g.name));
});

watch(
  () => props.visible,
  async (v) => {
    if (v) {
      selected.value.clear();
      searchQuery.value = "";
      scanError.value = null;
      scanning.value = true;
      try {
        games.value = await invoke<InstalledGame[]>("scan_games");
      } catch (e) {
        games.value = [];
        scanError.value = String(e);
      }
      scanning.value = false;
    }
  }
);

function toggleSelect(name: string) {
  const s = new Set(selected.value);
  if (s.has(name)) s.delete(name);
  else s.add(name);
  selected.value = s;
}

function toggleAll() {
  if (allSelected.value) {
    selected.value = new Set();
  } else {
    const s = new Set(selected.value);
    filteredGames.value.forEach((g) => s.add(g.name));
    selected.value = s;
  }
}

async function addSelected() {
  const toAdd = games.value.filter(
    (g) => selected.value.has(g.name) && g.exe_path.trim()
  );
  const missing = games.value.filter(
    (g) => selected.value.has(g.name) && !g.exe_path.trim()
  );

  if (missing.length > 0) {
    const names = missing.map((g) => g.name).join("、");
    alert(`以下游戏缺少 exe 路径，请手动指定：\n${names}`);
    return;
  }

  if (toAdd.length === 0) return;

  adding.value = true;
  let failCount = 0;
  for (const g of toAdd) {
    try {
      let coverPath: string | null = null;
      try {
        coverPath = await invoke<string>("extract_icon", {
          exePath: g.exe_path,
          gameName: g.name,
        });
      } catch {
        // icon extraction optional
      }
      await invoke("add_game", {
        name: g.name,
        exePath: g.exe_path,
        coverPath,
      });
    } catch {
      failCount++;
    }
  }
  adding.value = false;

  if (failCount > 0) {
    alert(`${failCount} 个游戏添加失败`);
  }

  emit("added");
  emit("close");
}

async function retryScan() {
  scanError.value = null;
  scanning.value = true;
  try {
    games.value = await invoke<InstalledGame[]>("scan_games");
  } catch (e) {
    games.value = [];
    scanError.value = String(e);
  }
  scanning.value = false;
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && props.visible) {
    emit("close");
  }
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onUnmounted(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <Teleport to="body">
    <div v-if="visible" class="modal-overlay" @click.self="emit('close')">
      <div class="scanner-modal">
        <h2 class="modal-title">扫描已安装游戏</h2>

        <div v-if="scanning" class="scanning-state">
          <div class="spinner"></div>
          <p>正在扫描本机已安装的游戏...</p>
        </div>

        <div v-else-if="scanError" class="error-state">
          <span class="error-icon">⚠️</span>
          <p class="error-msg">{{ scanError }}</p>
          <button class="btn-retry" @click="retryScan">重试</button>
        </div>

        <template v-else>
          <div class="scanner-toolbar">
            <div class="search-box">
              <span class="search-icon">🔍</span>
              <input
                v-model="searchQuery"
                type="text"
                placeholder="过滤游戏名称..."
                class="search-input"
              />
            </div>
            <button class="btn-toggle-all" @click="toggleAll">
              {{ allSelected ? "取消全选" : "全选" }}
            </button>
          </div>

          <div class="game-list">
            <div v-if="filteredGames.length === 0" class="empty-hint">
              {{ games.length === 0 ? "未扫描到游戏" : "无匹配结果" }}
            </div>
            <div
              v-for="g in filteredGames"
              :key="g.name"
              class="game-item"
              :class="{ selected: selected.has(g.name) }"
              @click="toggleSelect(g.name)"
            >
              <div class="checkbox-wrapper">
                <input
                  type="checkbox"
                  :checked="selected.has(g.name)"
                  class="custom-checkbox"
                  @click.stop
                  @change="toggleSelect(g.name)"
                />
              </div>
              <div class="game-info">
                <div class="game-name">{{ g.name }}</div>
                <div class="game-exe" :class="{ missing: !g.exe_path }">
                  {{ g.exe_path || "未检测到 exe 路径" }}
                </div>
              </div>
            </div>
          </div>

          <div class="scanner-footer">
            <span class="selected-count">已选 {{ selected.size }} / {{ games.length }}</span>
            <div class="footer-actions">
              <button class="btn-cancel" @click="emit('close')">取消</button>
              <button
                class="btn-confirm"
                :disabled="selected.size === 0 || adding"
                @click="addSelected"
              >
                {{ adding ? "添加中..." : "添加选中游戏" }}
              </button>
            </div>
          </div>
        </template>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.modal-overlay {
  position: fixed;
  inset: 0;
  z-index: 900;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.6);
  backdrop-filter: blur(4px);
}

.scanner-modal {
  width: 560px;
  max-width: 92vw;
  max-height: 80vh;
  display: flex;
  flex-direction: column;
  padding: 28px;
  background: rgba(16, 22, 48, 0.95);
  backdrop-filter: blur(20px);
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 16px;
  box-shadow: 0 16px 64px rgba(0, 0, 0, 0.5);
}

.modal-title {
  font-size: 1.2rem;
  font-weight: 700;
  color: var(--accent);
  margin-bottom: 20px;
  flex-shrink: 0;
}

.scanning-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 16px;
  padding: 48px 0;
  color: var(--text-secondary);
  font-size: 0.95rem;
}

.spinner {
  width: 36px;
  height: 36px;
  border: 3px solid rgba(59, 130, 246, 0.2);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.error-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 40px 0;
}

.error-icon {
  font-size: 2rem;
}

.error-msg {
  color: #fca5a5;
  font-size: 0.9rem;
  text-align: center;
  word-break: break-word;
  max-width: 400px;
}

.btn-retry {
  padding: 8px 18px;
  border: 1px solid rgba(59, 130, 246, 0.25);
  border-radius: 8px;
  background: rgba(59, 130, 246, 0.1);
  color: var(--accent);
  font-size: 0.88rem;
  cursor: pointer;
  transition: background 0.2s;
}

.btn-retry:hover {
  background: rgba(59, 130, 246, 0.18);
}

.scanner-toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
  flex-shrink: 0;
}

.search-box {
  position: relative;
  flex: 1;
  display: flex;
  align-items: center;
}

.search-icon {
  position: absolute;
  left: 12px;
  font-size: 0.8rem;
  pointer-events: none;
}

.search-input {
  width: 100%;
  padding: 8px 12px 8px 34px;
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 8px;
  background: rgba(16, 22, 48, 0.7);
  color: var(--text-primary);
  font-size: 0.88rem;
  outline: none;
  transition: border-color 0.2s, box-shadow 0.2s;
}

.search-input::placeholder {
  color: var(--text-muted);
}

.search-input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.12);
}

.btn-toggle-all {
  padding: 8px 16px;
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.85rem;
  cursor: pointer;
  transition: background 0.2s, border-color 0.2s;
  white-space: nowrap;
}

.btn-toggle-all:hover {
  background: rgba(59, 130, 246, 0.08);
  border-color: rgba(59, 130, 246, 0.35);
}

.game-list {
  flex: 1;
  overflow-y: auto;
  border: 1px solid rgba(59, 130, 246, 0.1);
  border-radius: 10px;
  background: rgba(8, 13, 31, 0.5);
  min-height: 200px;
  max-height: 400px;
}

.empty-hint {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 200px;
  color: var(--text-muted);
  font-size: 0.9rem;
}

.game-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  cursor: pointer;
  transition: background 0.15s;
  border-bottom: 1px solid rgba(59, 130, 246, 0.06);
}

.game-item:last-child {
  border-bottom: none;
}

.game-item:hover {
  background: rgba(59, 130, 246, 0.08);
}

.game-item.selected {
  background: rgba(59, 130, 246, 0.12);
}

.checkbox-wrapper {
  flex-shrink: 0;
}

.custom-checkbox {
  appearance: none;
  width: 18px;
  height: 18px;
  border: 2px solid rgba(59, 130, 246, 0.3);
  border-radius: 4px;
  background: transparent;
  cursor: pointer;
  position: relative;
  transition: background 0.15s, border-color 0.15s;
}

.custom-checkbox:checked {
  background: var(--accent);
  border-color: var(--accent);
}

.custom-checkbox:checked::after {
  content: "";
  position: absolute;
  left: 4px;
  top: 1px;
  width: 6px;
  height: 10px;
  border: solid #fff;
  border-width: 0 2px 2px 0;
  transform: rotate(45deg);
}

.game-info {
  flex: 1;
  min-width: 0;
}

.game-name {
  font-size: 0.9rem;
  font-weight: 500;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-exe {
  font-size: 0.78rem;
  color: var(--text-muted);
  margin-top: 2px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-exe.missing {
  color: var(--warning);
  font-style: italic;
}

.scanner-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 18px;
  flex-shrink: 0;
}

.selected-count {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.footer-actions {
  display: flex;
  gap: 10px;
}

.btn-cancel {
  padding: 8px 18px;
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.88rem;
  cursor: pointer;
  transition: background 0.2s, border-color 0.2s;
}

.btn-cancel:hover {
  background: rgba(59, 130, 246, 0.08);
  border-color: rgba(59, 130, 246, 0.3);
}

.btn-confirm {
  padding: 8px 18px;
  border: none;
  border-radius: 8px;
  background: var(--accent);
  color: #fff;
  font-size: 0.88rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s, box-shadow 0.2s;
}

.btn-confirm:hover:not(:disabled) {
  background: var(--accent-hover);
  box-shadow: 0 4px 16px rgba(59, 130, 246, 0.35);
}

.btn-confirm:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
