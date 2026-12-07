<script setup lang="ts">
import { home } from '@/routes';
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const props = defineProps<Props>();

const title = computed(() => {
    const map: Record<number, string> = {
        403: 'Forbidden',
        404: 'Page Not Found',
        419: 'Page Expired',
        429: 'Too Many Requests',
        500: 'Server Error',
        503: 'Service Unavailable',
    };
    return map[props.error.status] ?? `Error ${props.error.status}`;
});
</script>

<template>
    <Head :title="title" />

    <div
        class="flex min-h-screen flex-col items-center justify-center bg-background px-6 py-12 text-foreground"
    >
        <div class="mx-auto max-w-md text-center">
            <p class="text-sm font-semibold tracking-widest text-muted-foreground uppercase">
                {{ error.status }}
            </p>
            <h1 class="mt-2 text-3xl font-bold tracking-tight">
                {{ title }}
            </h1>
            <p class="mt-3 text-sm text-muted-foreground">
                {{ error.message }}
            </p>
            <div class="mt-6">
                <Link
                    :href="home()"
                    class="inline-flex items-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:opacity-90"
                >
                    Back to home
                </Link>
            </div>
        </div>
    </div>
</template>
