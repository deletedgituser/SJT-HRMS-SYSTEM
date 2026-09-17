import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { authService } from "../services/authService";
import type { AppError } from "../types/api";
import type {
  AuthenticatedUser,
  ChangePasswordRequest,
  InitialAccountRequest,
  LoginRequest,
  UpdateAccountRequest,
} from "../types/auth";

export const useAuthStore = defineStore("auth", () => {
  const user = ref<AuthenticatedUser | null>(null);
  const setupRequired = ref(false);
  const passwordMinLength = ref(12);
  const loading = ref(false);
  const initialized = ref(false);
  const error = ref<AppError | null>(null);
  const startupError = ref<AppError | null>(null);
  const authenticated = computed(() => user.value !== null);

  async function initialize() {
    if (initialized.value) return;
    loading.value = true;
    error.value = null;
    try {
      const status = await authService.getAppStatus();
      setupRequired.value = status.setupRequired;
      passwordMinLength.value = status.passwordMinLength;
      if (!status.setupRequired) {
        try {
          user.value = await authService.getCurrentUser();
        } catch {
          user.value = null;
        }
      }
    } catch (cause) {
      startupError.value = cause as AppError;
      error.value = startupError.value;
    } finally {
      initialized.value = true;
      loading.value = false;
    }
  }
  async function createInitialAccount(request: InitialAccountRequest) {
    return perform(
      () => authService.createInitialAccount(request),
      (value) => {
        user.value = value;
        setupRequired.value = false;
      },
    );
  }
  async function login(request: LoginRequest) {
    return perform(
      () => authService.login(request),
      (value) => {
        user.value = value;
      },
    );
  }
  async function logout() {
    await perform(() => authService.logout());
    user.value = null;
  }
  async function updateAccount(request: UpdateAccountRequest) {
    return perform(
      () => authService.updateAccount(request),
      (value) => {
        user.value = value;
      },
    );
  }
  async function changePassword(request: ChangePasswordRequest) {
    return perform(() => authService.changePassword(request));
  }
  async function perform<T>(
    operation: () => Promise<T>,
    onSuccess?: (value: T) => void,
  ) {
    loading.value = true;
    error.value = null;
    try {
      const value = await operation();
      onSuccess?.(value);
      return value;
    } catch (cause) {
      error.value = cause as AppError;
      throw cause;
    } finally {
      loading.value = false;
    }
  }
  return {
    user,
    authenticated,
    setupRequired,
    passwordMinLength,
    loading,
    initialized,
    error,
    startupError,
    initialize,
    createInitialAccount,
    login,
    logout,
    updateAccount,
    changePassword,
  };
});
