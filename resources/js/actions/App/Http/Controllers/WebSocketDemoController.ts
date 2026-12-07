import { defineParamRoute, defineRoute } from '@/lib/wayfinder';

export const store = defineRoute('/api/websocket/send', 'post');
export const destroy = defineParamRoute<'delete', number | { id: number }>(
    (param) => `/api/websocket/message/${typeof param === 'number' ? param : param.id}`,
    'delete',
);
