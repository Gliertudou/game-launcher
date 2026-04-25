<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Game } from "../types";

const props = defineProps<{
  visible: boolean;
  editGame?: Game | null;
}>();
const emit = defineEmits<{
  (e: "close"): void;
  (e: "saved"): void;
}>();

const name = ref("");
const exePath = ref("");
const category = ref("");
const coverPath = ref<string | null>(null);
const iconPreviewUrl = ref<string | null>(null);
const extracting = ref(false);
const saving = ref(false);
const extractError = ref<string | null>(null);

const isEditing = computed(() => !!props.editGame);
const canExtract = computed(() => exePath.value.trim().length > 0);
const canSave = computed(
  () => name.value.trim().length > 0 && exePath.value.trim().length > 0 && !saving.value
);

const isPermissionError = computed(() => {
  if (!extractError.value) return false;
  const msg = extractError.value.toLowerCase();
  return (
    msg.includes("权限") ||
    msg.includes("管理员") ||
    msg.includes("permission") ||
    msg.includes("admin") ||
    msg.includes("elevation")
  );
});

function loadGame(game: Game) {
  name.value = game.name;
  exePath.value = game.exe_path;
  category.value = game.category || "";
  coverPath.value = game.cover_path;
  iconPreviewUrl.value = game.cover_path ? convertFileSrc(game.cover_path) : null;
  extractError.value = null;
}

function resetForm() {
  name.value = "";
  exePath.value = "";
  category.value = "";
  coverPath.value = null;
  iconPreviewUrl.value = null;
  extracting.value = false;
  saving.value = false;
  extractError.value = null;
}

async function pickExeFile() {
  try {
    const result = await invoke<string | null>("pickExeFile");
    if (result) {
      exePath.value = result;
      if (!name.value.trim()) {
        const fileName = result.split("\\").pop() || result.split("/").pop() || "";
        name.value = fileName.replace(/\.exe$/i, "");
      }
    }
  } catch {
    // dialog cancelled
  }
}

async function extractIcon() {
  if (!canExtract.value) return;
  extracting.value = true;
  extractError.value = null;
  try {
    const result = await invoke<string>("extract_icon", {
      exePath: exePath.value,
      gameName: name.value || "unknown",
    });
    coverPath.value = result;
    iconPreviewUrl.value = convertFileSrc(result);
  } catch (e) {
    const msg = String(e);
    extractError.value = msg;
    coverPath.value = null;
    iconPreviewUrl.value = null;
  }
  extracting.value = false;
}

async function relaunchAdmin() {
  try {
    await invoke("relaunch_as_admin");
  } catch (e) {
    extractError.value = `重启失败: ${e}`;
  }
}

async function handleSave() {
  if (!canSave.value) return;
  saving.value = true;
  try {
    if (isEditing.value && props.editGame) {
      await invoke("update_game", {
        id: props.editGame.id,
        name: name.value,
        exePath: exePath.value,
        coverPath: coverPath.value,
        category: category.value || null,
      });
    } else {
      await invoke("add_game", {
        name: name.value,
        exePath: exePath.value,
        coverPath: coverPath.value,
      });
    }
    resetForm();
    emit("saved");
    emit("close");
  } catch (e) {
    alert(`${isEditing.value ? "更新" : "添加"}游戏失败: ${e}`);
  }
  saving.value = false;
}

function handleClose() {
  resetForm();
  emit("close");
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && props.visible) {
    handleClose();
  }
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onUnmounted(() => window.removeEventListener("keydown", onKeydown));

watch(
  () => props.visible,
  (v) => {
    if (v && props.editGame) {
      loadGame(props.editGame);
    }
  }
);
</script>

<template>
  <Teleport to="body">
    <div v-if="visible" class="modal-overlay" @click.self="handleClose">
      <div class="modal">
        <h2 class="modal-title">{{ isEditing ? "编辑游戏" : "添加游戏" }}</h2>

        <div class="form-group">
          <label class="form-label">游戏名称</label>
          <input
            v-model="name"
            type="text"
            placeholder="例如：Minecraft"
            class="form-input"
          />
        </div>

        <div class="form-group">
          <label class="form-label">exe 路径</label>
          <div class="exe-row">
            <input
              v-model="exePath"
              type="text"
              placeholder="例如：C:\Games\Minecraft.exe"
              class="form-input exe-input"
            />
            <button class="btn-browse" @click="pickExeFile">📂 浏览</button>
            <button
              class="btn-extract"
              :disabled="!canExtract || extracting"
              @click="extractIcon"
            >
              {{ extracting ? "提取中..." : "提取图标" }}
            </button>
          </div>
        </div>

        <div class="form-group">
          <label class="form-label">分类（可选）</label>
          <input
            v-model="category"
            type="text"
            placeholder="例如：RPG、FPS、独立游戏"
            class="form-input"
          />
        </div>

        <div v-if="extractError" class="error-row">
          <span class="error-text">{{ extractError }}</span>
          <button
            v-if="isPermissionError"
            class="btn-restart-admin"
            @click="relaunchAdmin"
          >
            🛡️ 以管理员身份重启
          </button>
        </div>

        <div v-if="iconPreviewUrl" class="icon-preview-row">
          <img :src="iconPreviewUrl" alt="游戏图标" class="icon-preview" />
          <span class="icon-hint">✅ 图标已提取</span>
        </div>

        <div class="modal-actions">
          <button class="btn-cancel" @click="handleClose">取消</button>
          <button class="btn-confirm" :disabled="!canSave" @click="handleSave">
            {{ saving ? "保存中..." : isEditing ? "保存修改" : "确认添加" }}
          </button>
        </div>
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

.modal {
  width: 500px;
  max-width: 90vw;
  padding: 32px;
  background: rgba(16, 22, 48, 0.95);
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

.exe-row {
  display: flex;
  gap: 6px;
}

.exe-input {
  flex: 1;
  min-width: 0;
}

.btn-browse {
  padding: 10px 12px;
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 8px;
  background: rgba(59, 130, 246, 0.06);
  color: var(--text-secondary);
  font-size: 0.82rem;
  cursor: pointer;
  white-space: nowrap;
  transition: background 0.2s, border-color 0.2s;
}

.btn-browse:hover {
  background: rgba(59, 130, 246, 0.12);
  border-color: rgba(59, 130, 246, 0.35);
}

.btn-extract {
  padding: 10px 12px;
  border: 1px solid rgba(59, 130, 246, 0.25);
  border-radius: 8px;
  background: rgba(59, 130, 246, 0.1);
  color: var(--accent);
  font-size: 0.82rem;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: background 0.2s, border-color 0.2s;
}

.btn-extract:hover:not(:disabled) {
  background: rgba(59, 130, 246, 0.18);
  border-color: rgba(59, 130, 246, 0.4);
}

.btn-extract:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.error-row {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 18px;
  padding: 12px;
  background: rgba(239, 68, 68, 0.08);
  border: 1px solid rgba(239, 68, 68, 0.2);
  border-radius: 8px;
}

.error-text {
  font-size: 0.82rem;
  color: #fca5a5;
  line-height: 1.5;
  word-break: break-word;
}

.btn-restart-admin {
  align-self: flex-start;
  padding: 7px 14px;
  border: 1px solid rgba(251, 191, 36, 0.3);
  border-radius: 6px;
  background: rgba(251, 191, 36, 0.1);
  color: #fbbf24;
  font-size: 0.82rem;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.2s, border-color 0.2s;
}

.btn-restart-admin:hover {
  background: rgba(251, 191, 36, 0.18);
  border-color: rgba(251, 191, 36, 0.5);
}

.icon-preview-row {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 18px;
  padding: 12px;
  background: rgba(34, 197, 94, 0.06);
  border: 1px solid rgba(34, 197, 94, 0.15);
  border-radius: 10px;
}

.icon-preview {
  width: 64px;
  height: 64px;
  border-radius: 10px;
  object-fit: contain;
  background: rgba(8, 13, 31, 0.6);
}

.icon-hint {
  font-size: 0.85rem;
  color: #86efac;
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

.btn-confirm:hover:not(:disabled) {
  background: var(--accent-hover);
  box-shadow: 0 4px 16px rgba(59, 130, 246, 0.35);
}

.btn-confirm:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
