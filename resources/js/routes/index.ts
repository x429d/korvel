import { defineRoute } from '@/lib/wayfinder';

export const home = defineRoute('/', 'get');
export const dashboard = defineRoute('/dashboard', 'get');
export const login = defineRoute('/login', 'get');
export const register = defineRoute('/register', 'get');
export const logout = defineRoute('/logout', 'post');
