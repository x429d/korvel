import { defineRoute } from '@/lib/wayfinder';

const ProfileController = {
    update: defineRoute('/settings/profile', 'patch'),
    destroy: defineRoute('/settings/profile', 'delete'),
};

export default ProfileController;
