export interface FieldErrors { fullName?: string; username?: string; password?: string; confirmPassword?: string; position?: string; organization?: string }
export function validateAccount(input: { fullName: string; username: string; password: string; confirmPassword: string }, minimum: number): FieldErrors {
  const errors: FieldErrors = {}
  if (!input.fullName.trim()) errors.fullName = 'Full name is required.'
  if (!input.username.trim()) errors.username = 'Username is required.'
  else if (!/^[a-zA-Z0-9._@-]+$/.test(input.username.trim())) errors.username = 'Use letters, numbers, dots, underscores, hyphens, or @.'
  if (input.password.length < minimum) errors.password = `Use at least ${minimum} characters.`
  if (input.password !== input.confirmPassword) errors.confirmPassword = 'Passwords must match.'
  return errors
}
