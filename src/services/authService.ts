import { command } from "./tauri";
import type {
  AppStatus,
  AuthenticatedUser,
  ChangePasswordRequest,
  InitialAccountRequest,
  LoginRequest,
  UpdateAccountRequest,
} from "../types/auth";

export const authService = {
  getAppStatus: () => command<AppStatus>("get_app_status"),
  createInitialAccount: (request: InitialAccountRequest) =>
    command<AuthenticatedUser>("create_initial_account", { request }),
  login: (request: LoginRequest) =>
    command<AuthenticatedUser>("login", { request }),
  logout: () => command<void>("logout"),
  getCurrentUser: () => command<AuthenticatedUser>("get_current_user"),
  updateAccount: (request: UpdateAccountRequest) =>
    command<AuthenticatedUser>("update_account", { request }),
  changePassword: (request: ChangePasswordRequest) =>
    command<void>("change_password", { request }),
};
