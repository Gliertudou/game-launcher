<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";

interface Game {
  id: number;
  name: string;
  exe_path: string;
  cover_path: string | null;
  category: string | null;
}

const games = ref<Game[]>([]);
const searchQuery = ref("");
const showModal = ref(false);
const contextMenu = ref<{ visible: boolean; x: number; y: number; gameId: number | null }>({
  visible: false,
  x: 0,
  y: 0,
  gameId: null,
});
const newGame = ref({ name: "", exePath: "" });
const launchingId = ref<number | null>(null);

const filteredGames = computed(() => {
  const q = searchQuery.value.toLowerCase().trim();
  if (!q) return games.value;
  return games.value.filter((g) => g.name.toLowerCase().includes(q));
});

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

async function fetchGames() {
  try {
    games.value = await invoke<Game[]>("get_games");
  } catch (e) {
    console.error("Failed to fetch games:", e);
  }
}

async function handleAddGame() {
  if (!newGame.value.name.trim() || !newGame.value.exePath.trim()) return;
  try {
    await invoke("add_game", {
      name: newGame.value.name,
      exePath: newGame.value.exePath,
    });
    newGame.value = { name: "", exePath: "" };
    showModal.value = false;
    await fetchGames();
  } catch (e) {
    console.error("Failed to add game:", e);
  }
}

async function handleLaunchGame(game: Game) {
  launchingId.value = game.id;
  try {
    await invoke("launch_game", { exePath: game.exe_path });
  } catch (e) {
    console.error("Failed to launch game:", e);
  }
  setTimeout(() => {
    launchingId.value = null;
  }, 800);
}

function handleContextMenu(e: MouseEvent, gameId: number) {
  e.preventDefault();
  contextMenu.value = { visible: true, x: e.clientX, y: e.clientY, gameId };
}

async function handleDeleteGame() {
  const id = contextMenu.value.gameId;
  contextMenu.value.visible = false;
  if (id === null) return;
  try {
    await invoke("delete_game", { id });
    await fetchGames();
  } catch (e) {
    console.error("Failed to delete game:", e);
  }
}

function closeContextMenu() {
  contextMenu.value.visible = false;
}

onMounted(fetchGames);
</script>

<template>
  <div class="app" @click="closeContextMenu">
    <header class="toolbar">
      <h1 class="logo">🎮 Game Launcher</h1>
      <div class="toolbar-actions">
        <div class="search-box">
          <span class="search-icon">🔍</span>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="搜索游戏..."
            class="search-input"
          />
        </div>
        <button class="btn-add" @click="showModal = true">+ 添加游戏</button>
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
          <div class="card-icon">🎮</div>
          <div class="card-name">{{ game.name }}</div>
        </div>
      </div>
    </main>

    <div v-if="contextMenu.visible" class="context-menu" :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }" @click.stop>
      <div class="context-menu-item delete" @click="handleDeleteGame">🗑️ 删除</div>
    </div>

    <Teleport to="body">
      <div v-if="showModal" class="modal-overlay" @click.self="showModal = false">
        <div class="modal" v-motion :initial="{ opacity: 0, scale: 0.9, y: 20 }" :enter="{ opacity: 1, scale: 1, y: 0, transition: { duration: 300, ease: 'easeOut' } }">
          <h2 class="modal-title">添加游戏</h2>
          <div class="form-group">
            <label class="form-label">游戏名称</label>
            <input
              v-model="newGame.name"
              type="text"
              placeholder="例如：Minecraft"
              class="form-input"
            />
          </div>
          <div class="form-group">
            <label class="form-label">exe 路径</label>
            <input
              v-model="newGame.exePath"
              type="text"
              placeholder="例如：C:\Games\Minecraft.exe"
              class="form-input"
            />
          </div>
          <div class="modal-actions">
            <button class="btn-cancel" @click="showModal = false">取消</button>
            <button class="btn-confirm" @click="handleAddGame">确认添加</button>
          </div>
        </div>
      </div>
    </Teleport>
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
  gap: 12px;
  padding: 28px 16px 22px;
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

.modal {
  width: 420px;
  max-width: 90vw;
  padding: 32px;
  background: rgba(16, 22, 48, 0.92);
  backdrop-filter: blur(20px);
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 16px;
  box-shadow: 0 16px 64px rgba(0, 0, 0, 0.5);
}

.modal-title {
  font-size: 1.25rem;
  font-weight: 700;
  color: var(--accent);
  margin-bottom: 24px;
}

.form-group {
  margin-bottom: 18px;
}

.form-label {
  display: block;
  font-size: 0.85rem;
  color: var(--text-secondary);
  margin-bottom: 8px;
  font-weight: 500;
}

.form-input {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 8px;
  background: rgba(16, 22, 48, 0.7);
  color: var(--text-primary);
  font-size: 0.9rem;
  outline: none;
  transition: border-color 0.2s, box-shadow 0.2s;
}

.form-input::placeholder {
  color: var(--text-muted);
}

.form-input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.12);
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 26px;
}

.btn-cancel {
  padding: 9px 20px;
  border: 1px solid rgba(59, 130, 246, 0.15);
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.9rem;
  cursor: pointer;
  transition: background 0.2s, border-color 0.2s;
}

.btn-cancel:hover {
  background: rgba(59, 130, 246, 0.08);
  border-color: rgba(59, 130, 246, 0.3);
}

.btn-confirm {
  padding: 9px 20px;
  border: none;
  border-radius: 8px;
  background: var(--accent);
  color: #fff;
  font-size: 0.9rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s, box-shadow 0.2s;
}

.btn-confirm:hover {
  background: var(--accent-hover);
  box-shadow: 0 4px 16px rgba(59, 130, 246, 0.35);
}
</style>
