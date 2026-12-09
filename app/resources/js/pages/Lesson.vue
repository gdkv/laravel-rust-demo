<script setup lang="ts">
import { onMounted } from 'vue';

const props = defineProps({
  lessonResult: {
    type: String,
    default: 'lol!'
  }
});

onMounted(() => {
    console.log('🫡 Hello!');
});
</script>

<template>
   <div>
     <code>
       {{ lessonResult }}
     </code>
   </div>
</template>
