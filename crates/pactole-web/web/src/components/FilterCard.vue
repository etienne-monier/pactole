<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useDisplay } from 'vuetify'

import { activeFilters } from '@/utils/filters'

const props = defineProps<{
  /** Applied filters that differ from their default, by key. */
  active?: Record<string, string>
}>()
const emit = defineEmits<{ apply: []; reset: []; clear: [key: string] }>()

const { t } = useI18n()
const { mdAndUp } = useDisplay()

// On small screens the filters start collapsed behind a summary of the active ones.
const open = ref(mdAndUp.value)
const chips = computed(() => activeFilters(props.active ?? {}, t))
</script>

<template>
  <VCard class="filter-card">
    <VCardText>
      <div v-if="!mdAndUp" class="filter-summary">
        <VBtn
          variant="text"
          size="small"
          prepend-icon="mdi-filter-variant"
          :append-icon="open ? 'mdi-chevron-up' : 'mdi-chevron-down'"
          :aria-expanded="open"
          @click="open = !open"
        >
          {{ t('common.filters') }}
        </VBtn>
        <VChip
          v-for="chip in chips"
          :key="chip.key"
          size="small"
          closable
          @click:close="emit('clear', chip.key)"
        >
          {{ chip.value ? `${chip.label}: ${chip.value}` : chip.label }}
        </VChip>
      </div>
      <template v-if="mdAndUp || open">
        <div class="filter-grid">
          <slot />
        </div>
        <div class="filter-actions">
          <slot name="actions">
            <VBtn variant="text" prepend-icon="mdi-filter-remove-outline" @click="emit('reset')">
              {{ t('common.reset') }}
            </VBtn>
            <VBtn color="primary" prepend-icon="mdi-filter-check-outline" @click="emit('apply')">
              {{ t('common.apply') }}
            </VBtn>
          </slot>
        </div>
      </template>
    </VCardText>
  </VCard>
</template>

<style scoped>
.filter-card {
  border: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}
.filter-summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  margin-bottom: 4px;
}
.filter-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
  gap: 12px;
  align-items: start;
}
.filter-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 12px;
}
</style>
