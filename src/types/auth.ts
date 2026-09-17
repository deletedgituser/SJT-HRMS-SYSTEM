export interface AuthenticatedUser {
  id: string
  fullName: string
  username: string
  position: string | null
  organization: string | null
}

export interface AppStatus {
  setupRequired: boolean
  passwordMinLength: number
}

export interface InitialAccountRequest {
  fullName: string
  username: string
  password: string
  confirmPassword: string
  position?: string
  organization?: string
}

export interface LoginRequest { username: string; password: string }
export interface UpdateAccountRequest { fullName: string; username: string; position?: string; organization?: string }
export interface ChangePasswordRequest { currentPassword: string; newPassword: string; confirmPassword: string }
