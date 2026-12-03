<script setup lang="ts">
import { onMounted } from 'vue';

const props = defineProps({
  welcomeText: {
    type: String,
    default: 'lol!'
  }
});

onMounted(() => {
    // console.log('🫡 Hello!');
});
</script>

<template>
    <div class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]">
       {{welcomeText}}
    </div>
</template>
