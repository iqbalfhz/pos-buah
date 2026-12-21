import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

// Browsers only offer service workers over HTTPS and on localhost.
const canOpenOffline = typeof navigator !== 'undefined' && 'serviceWorker' in navigator;

if (import.meta.env.PROD && canOpenOffline) {
    void navigator.serviceWorker.register('/sw.js');
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

if (import.meta.env.DEV && canOpenOffline) {
    // A production build tried on this address leaves its service worker behind.
    void navigator.serviceWorker
        .getRegistrations()
        .then((registrations) => registrations.forEach((registration) => void registration.unregister()));
}
