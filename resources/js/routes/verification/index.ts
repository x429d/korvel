import { defineRoute } from '@/lib/wayfinder';

export const send = defineRoute('/email/verification-notification', 'post');
