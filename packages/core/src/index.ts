export type * from './contract.gen';

// What Halogen promises: a component, a page or a plugin may rely on it.
export type {
    CustomFieldProps,
    FieldOptions,
    FieldUpload,
    CustomEntryProps,
    CustomColumnProps,
    CustomFilterProps,
    CustomLayoutProps,
    CustomWidgetProps,
    RenderHookProps,
    CustomPageProps,
} from './custom';
export {
    HALOGEN_CHANGE,
    HALOGEN_LAYOUT,
    HALOGEN_VISIT,
    type HalogenFieldElement,
    type HalogenColumnElement,
    type HalogenEntryElement,
    type HalogenFilterElement,
    type HalogenLayoutElement,
    type HalogenWidgetElement,
    type HalogenHookElement,
    type HalogenPageElement,
    type HalogenLayoutDetail,
    type HalogenVisitDetail,
} from './elements';
export type { BreadcrumbItem, LayoutProps } from './types';
export { VERSION, LUCIDE_VERSION } from './version';
export { RECORDS_CHANGED, COLLABORATION_UPDATED } from './broadcast-events';
export { formatNumber, formatKilobytes, limitWords, splitList } from './format';
export { type MessageKey, type Translator, type Locale, translator, directionOf, localeName } from './i18n';
export { isColor, colorClass, chartColor } from './color-map';
export { userStorageKey, storageOwnerKey, readJson, writeJson, removeStorage, forgetUserStorage } from './user-storage';
export type { HostForm, HostFormSnapshot } from './host-form';
export { rememberedQuery, rememberQuery, rememberedUrl, subscribeToRememberedQueries } from './remembered-query';
export { cspNonce } from './csp';
export { isBrowserClick, isPanelUrl, isSafeUrl, pageAddress, pathOf, resolveUrl, restoreAddress } from './url';
export { openDatabaseNotifications } from './toast';
export type { FormField } from './components';
export { initials } from './derive';
export type { FieldState } from './expr';
export type { FieldConflict } from './form-merge';
export {
    type AutosaveStatus,
    type FieldSnapshot,
    type FormSnapshot,
    type FormStore,
    type SaveFailure,
    changeField,
    leaveField,
} from './form-store';
// The session itself is `./form-session`'s, so that the shell doesn't load it.
export type { FormSession, FormSessionOptions, FormEndpoint, LiveEndpoint, ActionsEndpoint } from './form-session';
export type { FormValues } from './form-values';
export { iconNode } from './icon-nodes';
export { formatMoney, parseMoney, formatPattern } from './mask';
export { recordKey, recordTitle, cellState } from './record';
export { endSession, holdUnsavedForm } from './session-ended';
export {
    isWriting,
    isVisiting,
    subscribeToVisits,
    afterWrites,
    afterVisits,
    yieldToWrites,
    requestJson,
    isUnauthenticated,
    isConfirmationRequired,
    errorMessage,
    fieldErrors,
    ifMatch,
} from './writes';

// What only a renderer runs. Each has `@internal` where it is declared, which its type in `dist` keeps.
export { builtinName, hasOwnIcon } from './builtin-actions';
export { layoutSlot, bindElement, followElementVisits } from './elements';
export type { FieldProps, WithOnceProps } from './types';
export { loadCatalog, registerCatalog } from './catalog';
export { localeOf } from './i18n';
export { BAND_FOLDS_BELOW, WIDGETS_FOLD } from './counts-band';
export { pageStorageKey } from './user-storage';
export { openSavedView } from './saved-view-links';
export { fieldOptions } from './custom';
export { fieldQuery, fieldUrl } from './field-url';
export { hostForm } from './host-form';
export {
    holdsNested,
    isObject,
    keepSame,
    keyFaults,
    keyValueOf,
    keyValuePairs,
    sameItems,
    sameJson,
    type KeptRecord,
} from './json';
export {
    isBuiltin,
    isBuiltinColumn,
    type LayoutComponent,
    type EntryComponent,
    type ContentComponent,
    type FieldComponent,
    isLayout,
    unreachable,
    placement,
    entrySpan,
    isEntry,
    isContent,
    type StaticContent,
    isStaticContent,
    isCustomField,
    isCustomEntry,
    isCustomLayout,
    type RelatedLayout,
    isRelated,
    isRelatedRecord,
    type PresentedField,
    isPresented,
    shownComponents,
    shownFields,
    hasWizard,
    statusLabels,
} from './components';
export { textColor } from './color-map';
export { filtersQuery } from './remembered-query';
export { requestUrl } from './url';
export { resourceCacheTag, recordCacheTag, linkCacheTags } from './cache-tags';
export { isBlankText, trim, trimEnd } from './whitespace';
export { avatarClass } from './avatar-tone';
export { slug } from './derive';
export { errorsUnder, keepPageOnRefusal, refusalToast } from './errors';
export { fieldState } from './expr';
export {
    showsRequiredMark,
    withoutRequiredMarks,
    characterCount,
    hasError,
    inputFormat,
    descriptionId,
    titleId,
    hintId,
    errorId,
    typeMergeTag,
} from './field-text';
export { richTextLines } from './rich-text-lines';
export { localeMarks, requiredLocales } from './form-locales';
export { optionParent } from './form-around';
export { storeAt } from './form-store';
export { appliedFilters, initialValues, textValue, chosenOptionLabel, siblingChoices } from './form-values';
export { iconLabel, keepIconNodes, keepPageIconNodes, reportUndrawnIcon } from './icon-nodes';
export { hasLoadedProp } from './loaded-prop';
export { widgetError } from './widget-error';
export { clearLoginError, frameDraft } from './login';
export { homeGroups, homeRecords, type HomeItem, type HomeRecord } from './home';
export { isMember } from './member';
export {
    activeItem,
    type NavigationPlace,
    navigationPlace,
    recordCrumb,
    matches,
    navigationItems,
    mostUrgentBadge,
    backCrumb,
    countTone,
} from './navigation';
export {
    listUrl,
    recordUrl,
    breadcrumbItems,
    entryValue,
    inCurrency,
    ownCurrency,
    peekUrl,
    createPageProps,
} from './record';
export { entryOnRecord } from './entry-state';
export { listOf, withList } from './record-navigation';
export { recentRecords, recentRecordUrl, rememberRecord } from './recent-records';
export { formDraftKey, restoreDraft, rememberDraft } from './remember';
export { type FormPart, pageStarter, startControls } from './page-parts';
export { isAboveContent, type Place, placeOf, renderHookClass, renderHooksAt, renderHooksOn } from './render-hooks';
export { foldSearch, startsWords } from './search-fold';
export { holdBackgroundReloads, isPageVisit, watchLandings, watchPageVisits, watchSlowVisits } from './slow-visits';
export { watchStuck } from './stuck';
export { watchScrollEdges } from './scroll-edges';
export { getLeaving, keepEditing, leave, mayLeave, subscribeToLeaving } from './leaving';
export {
    MIN_COLUMN_WIDTH,
    MAX_COLUMN_WIDTH,
    defaultLayout,
    readLayout,
    writeLayout,
    orderedColumns,
    sameLayout,
    withVisibility,
    withWidth,
    withPinned,
    withMoved,
    withOrder,
} from './table-layout';
export {
    followPage,
    requestToaster,
    subscribeToToasts,
    hasToasts,
    toastTranslator,
    toastPanelPath,
    shownPanel,
    toastPlacement,
    coverWindowBottom,
    subscribeToWindowBottom,
    isWindowBottomCovered,
    subscribeToDatabaseNotificationsOpen,
} from './toast';
export { type ToastNotification, toastOptions } from './toast-options';
export { followOpening, hasLiveProp, isSocketLost, subscribeToSocket } from './socket';
export { QUEUED_RUNS, RUNS_INTERVAL, cancelRun, isGoing, queuedRuns, runState, runTitle } from './queued-runs';
export { CSS_HOOKS, HOOK_STATE, CHART_LABELS_HOOK, type CssHook } from './css-hooks';
export { UNDO_ACTION } from './undo';
export { previewRestore, restorableFields, restoreWrite } from './activity-restore';
export { followDownloads, followFiles } from './action-downloads';
export { followSession } from './session-ended';
export { followGateway } from './gateway';
export { MAX_WIDTHS, PHONE_SHEET, fieldWidth, modalWidth, pageWidth } from './width';
export { focusFirstEmpty } from './focus-first-empty';
export {
    describeUpdate,
    followVersion,
    isLeavingForUpdate,
    isPanelUpdated,
    subscribeToPanelUpdate,
} from './panel-update';
export { loadShown, PartLoadError, onRetry, resetFailedParts } from './part-load-error';
export { managerProp, showsTable, widgetNames, widgetProp } from './page-props';
export {
    type Appearance,
    getAppearance,
    initializeAppearance,
    subscribeToAppearance,
    updateAppearance,
} from './appearance';
export { reportFailure } from './report-failure';
export {
    visitOptions,
    isReturning,
    trackVisits,
    withRecordOrder,
    failed,
    isVisitingConfirmation,
    type RecordWrite,
} from './writes';
export { mediaBelow, type Breakpoint } from './breakpoint';
export {
    availableKeys,
    isSingleKey,
    type KeyBinding,
    pageKeyBindings,
    paletteKeys,
    readSingleKeys,
    subscribeToSingleKeys,
    writeSingleKeys,
} from './key-bindings';
