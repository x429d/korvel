import { defineRoute } from '@/lib/wayfinder';

const PasswordController = {
    update: defineRoute('/settings/password', 'put'),
};

export default PasswordController;
