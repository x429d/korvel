import { defineRoute } from '@/lib/wayfinder';

export const request = defineRoute('/forgot-password', 'get');
export const email = defineRoute('/forgot-password', 'post');
export const update = defineRoute('/reset-password', 'post');
