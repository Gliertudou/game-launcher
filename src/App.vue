<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Game } from "./types";
import InstalledGamesScanner from "./components/InstalledGamesScanner.vue";
import AddGameDialog from "./components/AddGameDialog.vue";

interface Toast {
  id: number;
  message: string;
  type: "error" | "success";
}

const games = ref<Game[]>([]);
const searchQuery = ref("");
const showAddModal = ref(false);
const showEditModal = ref(false);
const showScannerModal = ref(false);
const editingGame = ref<Game | null>(null);
const contextMenu = ref<{ visible: boolean; x: number; y: number; gameId: number | null }>({
  visible: false,
  x: 0,
  y: 0,
  gameId: null,
});
const launchingId = ref<number | null>(null);
const toasts = ref<Toast[]>([]);
let toastId = 0;

function showToast(message: string, type: "error" | "success" = "error") {
  const id = toastId++;
  toasts.value.push({ id, message, type });
  setTimeout(() => {
    toasts.value = toasts.value.filter((t) => t.id !== id);
  }, 3000);
}

const filteredGames = computed(() => {
  const q = searchQuery.value.toLowerCase().trim();
  if (!q) return games.value;
  return games.value.filter((g) => g.name.toLowerCase().includes(q));
});

const gameCount = computed(() => games.value.length);

function cardEnterTransition(index: number) {
  return {
    opacity: 1,
    scale: 1,
    y: 0,
    transition: {
      duration: 400,
      ease: "easeOut",
      delay: index * 80,
    },
  };
}

function getIconUrl(coverPath: string | null): string | null {
  if (!coverPath) return null;
  return convertFileSrc(coverPath);
}

function formatLastPlayed(iso: string | null): string {
  if (!iso) return "";
  try {
    const d = new Date(iso);
    const now = new Date();
    const diffMs = now.getTime() - d.getTime();
    const diffMin = Math.floor(diffMs / 60000);
    if (diffMin < 1) return "刚刚";
    if (diffMin < 60) return `${diffMin} 分钟前`;
    const diffH = Math.floor(diffMin / 60);
    if (diffH < 24) return `${diffH} 小时前`;
    const diffD = Math.floor(diffH / 24);
    if (diffD < 30) return `${diffD} 天前`;
    return d.toLocaleDateString("zh-CN");
  } catch {
    return "";
  }
}

async function fetchGames() {
  try {
    games.value = await invoke<Game[]>("get_games");
  } catch (e) {
    showToast(`加载游戏列表失败: ${e}`, "error");
  }
}

async function handleLaunchGame(game: Game) {
  launchingId.value = game.id;
  try {
    await invoke("launch_game", { gameId: game.id, exePath: game.exe_path });
    showToast(`${game.name} 启动成功`, "success");
  } catch (e) {
    showToast(`启动失败: ${e}`, "error");
  }
  setTimeout(() => {
    launchingId.value = null;
    fetchGames();
  }, 800);
}

function handleContextMenu(e: MouseEvent, gameId: number) {
  e.preventDefault();
  contextMenu.value = { visible: true, x: e.clientX, y: e.clientY, gameId };
}

function findGameById(id: number): Game | undefined {
  return games.value.find((g) => g.id === id);
}

async function handleDeleteGame() {
  const id = contextMenu.value.gameId;
  contextMenu.value.visible = false;
  if (id === null) return;
  try {
    await invoke("delete_game", { id });
    showToast("游戏已删除", "success");
    await fetchGames();
  } catch (e) {
    showToast(`删除失败: ${e}`, "error");
  }
}

function handleEditGame() {
  const id = contextMenu.value.gameId;
  contextMenu.value.visible = false;
  if (id === null) return;
  const game = findGameById(id);
  if (game) {
    editingGame.value = game;
    showEditModal.value = true;
  }
}

function closeContextMenu() {
  contextMenu.value.visible = false;
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    closeContextMenu();
  }
}

onMounted(() => {
  fetchGames();
  window.addEventListener("keydown", onKeydown);
});
onUnmounted(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="app" @click="closeContextMenu">
    <header class="toolbar">
      <h1 class="logo">🎮 Game Launcher</h1>
      <div class="toolbar-actions">
        <span class="game-count">{{ gameCount }} 款游戏</span>
        <div class="search-box">
          <span class="search-icon">🔍</span>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="搜索游戏..."
            class="search-input"
          />
        </div>
        <button class="btn-scan" @click="showScannerModal = true">📡 扫描游戏</button>
        <button class="btn-add" @click="showAddModal = true">+ 添加游戏</button>
      </div>
    </header>

    <main class="game-grid-container">
      <div v-if="filteredGames.length === 0" class="empty-state">
        <span class="empty-icon">🕹️</span>
        <p>{{ searchQuery ? '未找到匹配的游戏' : '还没有添加游戏，点击上方按钮开始' }}</p>
      </div>
      <div v-else class="game-grid">
        <div
          v-for="(game, index) in filteredGames"
          :key="game.id"
          v-motion
          :initial="{ opacity: 0, scale: 0.8, y: 20 }"
          :visible="cardEnterTransition(index)"
          :hover="{
            scale: 1.03,
            y: -6,
            boxShadow: '0 8px 32px rgba(59, 130, 246, 0.35), 0 0 0 1px rgba(59, 130, 246, 0.3)',
            transition: { duration: 250 }
          }"
          :tap="{
            scale: 0.95,
            transition: { duration: 100 }
          }"
          class="game-card"
          :class="{ launching: launchingId === game.id }"
          @click="handleLaunchGame(game)"
          @contextmenu="handleContextMenu($event, game.id)"
        >
          <div class="card-icon">
            <img
              v-if="getIconUrl(game.cover_path)"
              :src="getIconUrl(game.cover_path)!"
              alt=""
              class="card-icon-img"
            />
            <span v-else>🎮</span>
          </div>
          <div class="card-name">{{ game.name }}</div>
          <div v-if="game.play_count > 0" class="card-stats">
            <span class="play-count">▶ {{ game.play_count }}</span>
            <span v-if="game.last_played" class="last-played">{{ formatLastPlayed(game.last_played) }}</span>
          </div>
        </div>
      </div>
    </main>

    <div v-if="contextMenu.visible" class="context-menu" :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }" @click.stop>
      <div class="context-menu-item" @click="handleEditGame">✏️ 编辑</div>
      <div class="context-menu-item delete" @click="handleDeleteGame">🗑️ 删除</div>
    </div>

    <div class="toast-container">
      <TransitionGroup name="toast">
        <div
          v-for="toast in toasts"
          :key="toast.id"
          class="toast"
          :class="toast.type"
        >
          {{ toast.type === 'error' ? '❌' : '✅' }} {{ toast.message }}
        </div>
      </TransitionGroup>
    </div>

    <AddGameDialog
      :visible="showAddModal"
      @close="showAddModal = false"
      @saved="fetchGames"
    />

    <AddGameDialog
      :visible="showEditModal"
      :edit-game="editingGame"
      @close="showEditModal = false; editingGame = null"
      @saved="fetchGames"
    />

    <InstalledGamesScanner
      :visible="showScannerModal"
      @close="showScannerModal = false"
      @added="fetchGames"
    />
  </div>
</template>

<style scoped>
.app {
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: linear-gradient(160deg, #080d1f 0%, #0f1429 50%, #0a0f20 100%);
  color: var(--text-primary);
  overflow: hidden;
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 28px;
  background: rgba(8, 13, 31, 0.85);
  backdrop-filter: blur(16px);
  border-bottom: 1px solid rgba(59, 130, 246, 0.1);
  flex-shrink: 0;
}

.logo {
  font-size: 1.3rem;
  font-weight: 700;
  color: var(--accent);
  letter-spacing: 0.5px;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 14px;
}

.game-count {
  font-size: 0.82rem;
  color: var(--text-muted);
  padding: 4px 10px;
  background: rgba(59, 130, 246, 0.06);
  border-radius: 12px;
}

.search-box {
  position: relative;
  display: flex;
  align-items: center;
}

.search-icon {
  position: absolute;
  left: 12px;
  font-size: 0.85rem;
  pointer-events: none;
}

.search-input {
  width: 240px;
  padding: 9px 14px 9px 36px;
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 8px;
  background: rgba(16, 22, 48, 0.7);
  backdrop-filter: blur(12px);
  color: var(--text-primary);
  font-size: 0.9rem;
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

.btn-scan {
  padding: 9px 20px;
  border: 1px solid rgba(59, 130, 246, 0.25);
  border-radius: 8px;
  background: rgba(59, 130, 246, 0.1);
  color: var(--accent);
  font-size: 0.9rem;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.2s, border-color 0.2s, box-shadow 0.2s;
}

.btn-scan:hover {
  background: rgba(59, 130, 246, 0.18);
  border-color: rgba(59, 130, 246, 0.4);
  box-shadow: 0 4px 16px rgba(59, 130, 246, 0.2);
}

.btn-scan:active {
  transform: scale(0.97);
}

.btn-add {
  padding: 9px 20px;
  border: none;
  border-radius: 8px;
  background: var(--accent);
  color: #fff;
  font-size: 0.9rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s, box-shadow 0.2s, transform 0.15s;
}

.btn-add:hover {
  background: var(--accent-hover);
  box-shadow: 0 4px 16px rgba(59, 130, 246, 0.35);
}

.btn-add:active {
  background: var(--accent-active);
  transform: scale(0.97);
}

.game-grid-container {
  flex: 1;
  overflow-y: auto;
  padding: 28px;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: var(--text-muted);
  gap: 12px;
}

.empty-icon {
  font-size: 3rem;
  opacity: 0.5;
}

.game-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 20px;
}

.game-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 28px 16px 18px;
  background: rgba(16, 22, 48, 0.7);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 12px;
  cursor: pointer;
  transition: border-color 0.25s;
  user-select: none;
}

.game-card:hover {
  border-color: rgba(59, 130, 246, 0.4);
}

.game-card.launching {
  animation: pulse-glow 0.6s ease-out;
}

@keyframes pulse-glow {
  0% { box-shadow: 0 0 0 0 rgba(59, 130, 246, 0.5); }
  100% { box-shadow: 0 0 24px 8px rgba(59, 130, 246, 0); }
}

.card-icon {
  font-size: 2.4rem;
  line-height: 1;
  width: 64px;
  height: 64px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.card-icon-img {
  width: 64px;
  height: 64px;
  border-radius: 10px;
  object-fit: contain;
  background: rgba(8, 13, 31, 0.5);
}

.card-name {
  font-size: 0.88rem;
  font-weight: 500;
  color: var(--text-primary);
  text-align: center;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.card-stats {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 0.72rem;
  color: var(--text-muted);
}

.play-count {
  color: var(--accent);
  font-weight: 500;
}

.last-played {
  opacity: 0.7;
}

.context-menu {
  position: fixed;
  z-index: 1000;
  min-width: 140px;
  background: rgba(16, 22, 48, 0.92);
  backdrop-filter: blur(16px);
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 8px;
  padding: 6px 0;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
}

.context-menu-item {
  padding: 9px 18px;
  font-size: 0.88rem;
  cursor: pointer;
  transition: background 0.15s;
}

.context-menu-item:hover {
  background: rgba(59, 130, 246, 0.12);
}

.context-menu-item.delete {
  color: var(--error);
}

.toast-container {
  position: fixed;
  top: 20px;
  right: 20px;
  z-index: 2000;
  display: flex;
  flex-direction: column;
  gap: 10px;
  pointer-events: none;
}

.toast {
  padding: 12px 20px;
  border-radius: 8px;
  font-size: 0.88rem;
  backdrop-filter: blur(16px);
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.4);
  pointer-events: auto;
  max-width: 380px;
  word-break: break-word;
}

.toast.error {
  background: rgba(239, 68, 68, 0.15);
  border: 1px solid rgba(239, 68, 68, 0.3);
  color: #fca5a5;
}

.toast.success {
  background: rgba(34, 197, 94, 0.15);
  border: 1px solid rgba(34, 197, 94, 0.3);
  color: #86efac;
}

.toast-enter-active {
  transition: all 0.3s ease-out;
}

.toast-leave-active {
  transition: all 0.25s ease-in;
}

.toast-enter-from {
  opacity: 0;
  transform: translateX(40px);
}

.toast-leave-to {
  opacity: 0;
  transform: translateX(40px);
}
</style>
