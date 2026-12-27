<script setup lang="ts">
import {
    recordTitle,
    withRecordOrder,
    type Board,
    type BoardColumnRecords,
    type Column,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import {
    boardLanes,
    boardMessage,
    filteredLanes,
    laneOf,
    leavesList,
    movedOrder,
    tellLeft,
    withMovedCard,
    type BoardMove,
    type BoardOptions,
} from '@halogenhq/core/board';
import { isSelecting, type ListParams } from '@halogenhq/core/table';
import { computed, useId, useTemplateRef } from 'vue';
import CardMenu from '@/components/table/data-table-board-menu/card-menu.vue';
import { createCardMenu } from '@/components/table/data-table-board-menu/controller';
import { useRows, type RowState } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useRecordWrite } from '@/lib/use-record-write';
import { useNavigation } from '@/lib/use-row-navigation';
import { useSnapshot } from '@/lib/use-snapshot';
import BoardItem from './board-item.vue';
import BoardLane from './board-lane.vue';
import { Root, type BoardRoot } from './parts';

type PageProps = { records: Records; boardColumns?: BoardColumnRecords[] | null };

// A list's records in columns by the value of one of theirs, whose cards the user moves between them.
const { resource, base, board, columns, records, query, cards, shownColumns, ordered } = defineProps<{
    // On the list's card, whose edge the columns keep clear of.
    isOnCard?: boolean;
    resource: Resource;
    // The resource's address, which a reorder writes under.
    base: string;
    board: Board;
    columns: BoardColumnRecords[];
    records: Records;
    query: TableQuery;
    cards: RowState[];
    // The shown columns, which a card lists, and the one whose value links its record.
    shownColumns: Column[];
    linkColumn: string | undefined;
    loading: boolean;
    // A phone's window, where a card's menu opens as a bottom sheet.
    narrow: boolean;
    // Whether the cards of a column change places, which writes the table's own order.
    ordered: boolean;
}>();
const emit = defineEmits<{ visit: [changes: ListParams] }>();
const t = useTranslator();
const rows = useRows();
const write = useRecordWrite(() => resource);
const instructions = useId();
const facts = useId();
useNavigation('cards');

const lanes = computed(() => boardLanes(board, columns));
const shownLanes = computed(() => filteredLanes(lanes.value, board, resource.table.filters, query.filters));
const actions = computed(() => ({ group: resource.table.recordActions }));
const controller = createCardMenu();
const lists = computed(() => {
    const keys: Record<string, string[]> = Object.fromEntries(columns.map(({ value }) => [value ?? '', []]));
    for (const { key, record } of cards) keys[laneOf(board, record)]?.push(key);
    return keys;
});
const byKey = computed(() => new Map(cards.map((state) => [state.key, state])));
// The column says what the badge of the same value would.
const cardColumns = computed(() => shownColumns.filter((column) => column.name !== board.column));
const selects = computed(() => cards.some(({ canSelect }) => canSelect));
const selecting = useSnapshot(rows.selection, isSelecting);
const canEdit = (state: RowState) => rows.edit(state, board.column) !== null;

function move(moved: BoardMove) {
    const state = byKey.value.get(moved.key);
    if (!state) return;
    const keyName = resource.recordRouteKeyName;
    if (moved.from === moved.to) {
        const keys = movedOrder(records.data, keyName, moved);
        write({
            method: 'post',
            url: `${base}/reorderings`,
            data: () => ({ keys, key: moved.key }),
            optimistic: (props) => ({ records: withRecordOrder(props.records as Records, keyName, keys) }),
        });
        return;
    }
    const edit = rows.edit(state, board.column);
    if (!edit) return;
    write({
        method: 'patch',
        url: edit.url,
        data: () => ({ value: moved.to === '' ? null : moved.to, version: edit.version() ?? null }),
        optimistic: (props) => {
            const next = withMovedCard(props as unknown as PageProps, board, keyName, moved);
            return { records: next.records, boardColumns: next.boardColumns };
        },
        onAnswer: (page) => {
            if (!leavesList(page.props as unknown as PageProps, board, keyName, moved)) return;
            const label = recordTitle(resource, state.record);
            const column = lanes.value.find(({ key }) => key === moved.to)?.label ?? t('table.board.blank');
            tellLeft(page.flash, label, t('table.board.left_list', { label, column }));
        },
    });
}

const options = computed((): BoardOptions => {
    const say = boardMessage(t, ordered);
    return {
        value: lists.value,
        onMove: move,
        ordered,
        onCardToggle: (key) => {
            if (byKey.value.get(key)?.canSelect) rows.selection.toggleRow(key);
        },
        // A column that a filter hides has no element to name it.
        message: ({ list, ...message }) =>
            say({ ...message, list: lanes.value.find(({ key }) => key === list)?.label ?? list }),
    };
});
const root = useTemplateRef<BoardRoot>('root');
// The menu gives the focus back to the card first, which keeps it as it moves.
const moveTo = (key: string, to: string) => void requestAnimationFrame(() => root.value?.move(key, to));
</script>

<template>
    <div
        :data-selecting="selecting ? '' : undefined"
        :class="cn('group/board flex min-w-0 flex-col gap-2', isOnCard && 'px-4 pb-4')"
    >
        <span :id="instructions" hidden>{{
            t(ordered ? 'table.board.instructions' : 'table.board.instructions_unordered')
        }}</span>
        <!-- Under a wide list too, the columns run to the card's edge. -->
        <Root
            ref="root"
            :options="options"
            v-bind="{ role: 'group', 'aria-label': resource.table.heading ?? resource.navigationLabel }"
            :aria-busy="loading"
            :class="
                cn(
                    'flex min-h-72 items-stretch gap-3 overflow-x-auto pb-2 max-sm:-mx-4 max-sm:snap-x max-sm:snap-proximity max-sm:has-data-dragging:snap-none max-sm:scroll-px-4 max-sm:px-4',
                    isOnCard && '-mx-4 scroll-px-4 px-4',
                    loading && 'opacity-60 transition-opacity duration-100',
                )
            "
        >
            <template #default="{ state: { lists: shown } }">
                <BoardLane
                    v-for="lane in shownLanes"
                    :key="lane.key"
                    :lane="lane"
                    :shown="lists[lane.key]?.length ?? 0"
                    :selects="selects"
                    :resource="resource"
                    :query="query"
                    :loading="loading"
                    @visit="(changes) => emit('visit', changes)"
                >
                    <template v-for="(key, index) in shown[lane.key] ?? []" :key="key">
                        <BoardItem
                            v-if="byKey.has(key)"
                            :state="byKey.get(key)!"
                            :column="lane.key"
                            :index="index"
                            :label="recordTitle(resource, byKey.get(key)!.record)"
                            :is-fixed="!canEdit(byKey.get(key)!)"
                            :ordered="ordered"
                            :facts-id="`${facts}-${key}`"
                            :instructions="instructions"
                            :controller="controller"
                            :columns="cardColumns"
                            :link-column="linkColumn"
                        />
                    </template>
                </BoardLane>
                <CardMenu
                    :controller="controller"
                    :sheet="narrow"
                    :cards="byKey"
                    :actions="actions"
                    :lanes="lanes"
                    :lane-of="(state) => laneOf(board, state.record)"
                    :can-move="canEdit"
                    @move="moveTo"
                />
            </template>
        </Root>
    </div>
</template>
