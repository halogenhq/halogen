<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountDeletion;
use Halogen\Accounts\Devices;
use Halogen\Accounts\EmailVerification;
use Halogen\Accounts\MultiFactor\FactorState;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Page as HeaderPage;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Ai\AccountAccess;
use Halogen\Ai\TokenOffer;
use Halogen\CustomPage;
use Halogen\Dashboard;
use Halogen\Discussions\DiscussionAccess;
use Halogen\Discussions\DiscussionProp;
use Halogen\Discussions\Mutes;
use Halogen\Events\PageSaved;
use Halogen\Files\FileSaves;
use Halogen\Files\RecordFiles;
use Halogen\Form\AiAccess;
use Halogen\Form\Field;
use Halogen\Form\Layout;
use Halogen\Form\ShownForm;
use Halogen\FormPage;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\Catalog;
use Halogen\Http\DashboardFilters;
use Halogen\Http\DashboardLayouts;
use Halogen\Http\EntityTag;
use Halogen\Http\NoRecord;
use Halogen\Http\PageForm;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\Http\PageSave;
use Halogen\Http\PanelGuard;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\Reload;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SafeUrl;
use Halogen\Http\StaleRecord;
use Halogen\Http\SubNavigation;
use Halogen\I18n\Words;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\AccountDeletionState;
use Halogen\Schema\ActionItem;
use Halogen\Schema\ActionRecord;
use Halogen\Schema\AiAccessState;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\Dashboard as DashboardSchema;
use Halogen\Schema\DevicesState;
use Halogen\Schema\DiscussionMailState;
use Halogen\Schema\EntryStates;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\Page as Schema;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\Status;
use Halogen\Schema\Widget as WidgetSchema;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Halogen\Support\Responsive;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Widgets\Context;
use Halogen\Widgets\WidgetProps;
use Halogen\Widgets\WidgetTables;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Inertia\DeferProp;
use Inertia\Inertia;
use Inertia\Response;
use LogicException;

/** @internal */
final readonly class PageController
{
    private PageResource $resource;

    public function __construct(
        private PanelResources $resources,
        private PanelNavigation $navigation,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private ActionStates $states,
        private SubNavigation $tabs,
        private RecordValues $values,
        #[RouteParameter('resource')] string $resource,
    ) {
        $found = $resources->get($resource);
        $this->resource = $found instanceof PageResource ? $found : throw new LogicException("{$resource} is no page.");
    }

    public function show(Request $request, RecordForm $form, PageForm $data, RecordEntries $entries, WidgetTables $tables, WidgetProps $widgets, RecordFiles $files, AccountDeletion $deletion, PanelDefinition $panel, DiscussionAccess $discussions, DiscussionProp $discussion, Mutes $mutes, FactorState $state, Container $container): Response
    {
        $page = $this->resource->page;
        if (! $page instanceof Page) {
            throw new LogicException($page::class.' shows no form.');
        }
        if (Reload::isOfShared($request, PageComponent::PagesShow->value)) {
            return Inertia::render(PageComponent::PagesShow->value);
        }
        $answer = $page instanceof FormPage ? $this->access->inspect($this->resource, 'update') : null;
        $isSubmitted = $answer?->allowed() ?? false;
        // Read before the data, so that a save in between shows as a conflict and never as this version.
        $version = $isSubmitted && ! $page instanceof OfRecord ? $page->version() : null;
        $mounted = $page->mount();
        if ($isSubmitted && $page instanceof OfRecord && PageForm::isChecked($this->resource)) {
            $version = PageForm::versionOf($mounted);
        }
        $operation = match (true) {
            ! $isSubmitted => Operation::View,
            $mounted === null => Operation::Create,
            default => Operation::Edit,
        };
        $fields = $form->fields($this->resource, null);
        $shown = $this->actionSchema->form($this->resource, $fields, null);
        $states = $mounted === null ? new EntryStates(new Map, new Map) : $entries->input($shown, $this->resource->resolveForm()->entries(), $mounted, $operation);
        $held = $mounted === null ? null : InputClass::values($mounted);
        $values = $mounted === null ? array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), $fields)) : $data->shown($fields, $mounted);
        $isProfile = $page::class === $panel->accounts->profile;
        $user = Auth::user();
        $factors = $isProfile && $user !== null ? $state->of($user) : null;
        $rendered = $this->resource->resolveForm()->rendered($operation, $fields, $states->values->entries);
        $record = $mounted === null ? null : [...$states->values->entries, ...$values, ...$rendered, ...($version === null ? [] : ['$version' => EntityTag::of(PageForm::key($this->resource), $version)])];
        $formActions = $isSubmitted ? $this->states->of($this->resource, $this->actions->ofForm($this->resource, $shown, $operation)->all(), null) : new Map;
        $source = $this->resource->source();
        $header = $this->header();
        $schema = new Schema(
            form: $this->resource->resolveForm()->toSchema($shown),
            slug: $this->resource->path(),
            title: ($page instanceof OfRecord ? $page->heading($mounted) : null) ?? $page->title(),
            headerActions: $header['headerActions'] ?: Absent::Property,
            maxContentWidth: $page->maxContentWidth() ?? Absent::Property,
            subheading: $page->subheading() ?? Absent::Property,
            submit: $isSubmitted ?: Absent::Property,
            submitDenial: $answer !== null && $answer->denied() ? ActionStates::reason($answer) ?? Words::text('This action is unauthorized.') : Absent::Property,
            submitLabel: $isSubmitted ? $page->submitLabel() ?? Absent::Property : Absent::Property,
        );
        unset($header['headerActions']);
        $drawn = $states->iconNodes;
        $above = $this->navigationProps($page->title());
        $icons = [...IconDrawings::in($schema, $factors, $formActions, $header['actionStates'], $above['subNavigation'] ?? [])->entries ?? [], ...$drawn instanceof Map ? $drawn->entries : []];

        return Inertia::render(PageComponent::PagesShow->value, [
            'page' => $schema,
            ...($record === null ? [] : ['record' => $record]),
            'optionLabels' => fn (): Map => $mounted === null ? $form->optionLabels($fields, null, $operation) : $form->labels($fields, $data->stored($fields, $mounted), $operation),
            ...($source === null ? [] : ['table' => fn (): array => $tables->ofSource($source, $request)]),
            'formActions' => $formActions,
            'isProfile' => $isProfile,
            ...($isProfile && ! ($panel->accounts->hasPasswordLogin && $container->make(PanelGuard::class)->isSession()) ? ['withoutPasswordLogin' => true] : []),
            ...($isProfile && $panel->accounts->multiFactor !== null ? ['multiFactorAuthentication' => $factors] : []),
            ...$this->devices($request, $isProfile ? $user : null, $container),
            ...($isProfile && $user !== null && $panel->collaboration->switchesMail() ? ['discussionMail' => new DiscussionMailState(! $mutes->isMuted($user), url($this->resources->url($this->resource, 'discussion-mail')))] : []),
            ...($isProfile && $panel->accounts->deletesAccounts ? ['accountDeletion' => $this->accountDeletion($deletion)] : []),
            ...$this->aiAccess($shown, $panel, $container),
            ...$widgets->ofPage($request, $page, $this->resource->parentResource(), $this->resource->parentRecord()),
            'entryUrls' => $states->urls,
            ...$discussion->of($discussions->ofPage($this->resource)),
            ...$files->ofForm($this->resource, NoRecord::holding($held ?? []), $fields, $values),
            ...$header,
            ...$above,
            ...$icons === [] ? [] : ['iconNodes' => new Map($icons)],
        ]);
    }

    public function dashboard(Request $request, RecordForm $form, DashboardFilters $filters, WidgetProps $widgets, DashboardLayouts $layouts, PanelDefinition $panel): Response
    {
        $page = $this->resource->page;
        if (! $page instanceof Dashboard) {
            throw new LogicException($page::class.' shows no widgets.');
        }
        if (Reload::isOfShared($request, PageComponent::Dashboard->value)) {
            return Inertia::render(PageComponent::Dashboard->value);
        }
        $fields = $form->fields($this->resource, null);
        [$input, $values, $errors] = $filters->read($request, $this->resource, $page, $fields);
        $keepsLayouts = DashboardLayouts::has($panel, $page) && Auth::check();
        $stored = $keepsLayouts ? $layouts->stored($this->resource) : null;
        $spans = array_column($stored ?? [], 'columnSpan', 'name');
        [$shown, $data] = $widgets->of($request, WidgetProps::placed($page->widgets()), new Context($input), spans: $spans);
        [$added, $addedData] = $widgets->of($request, $this->resource->panelWidgets(), new Context, spans: $spans);
        [$shown, $data] = [[...$shown, ...$added], [...$data, ...$addedData]];
        $layout = null;
        if ($keepsLayouts) {
            [$shown, $layout] = $layouts->arrange($this->resource, $stored, $shown);
            $data = array_intersect_key($data, array_flip(array_map(fn (WidgetSchema $widget): string => "widget:{$widget->name}", $shown)));
        }
        $header = $this->header();
        $schema = $fields === [] ? null : $this->resource->resolveForm()->toSchema($this->actionSchema->form($this->resource, $fields, null));
        $columns = $page->columns();
        $dashboard = new DashboardSchema(
            columns: is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns),
            title: $page->title(),
            url: $this->resources->url($this->resource, 'index'),
            widgets: $shown,
            filters: $schema ?? Absent::Property,
            filtersInModal: $page->hasFiltersInModal() ?: Absent::Property,
            headerActions: $header['headerActions'] ?: Absent::Property,
            layout: $layout ?? Absent::Property,
            persistFilters: $page->shouldPersistFilters() ?: Absent::Property,
        );
        unset($header['headerActions']);
        $navigation = $this->navigationProps($page->title());

        return Inertia::render(PageComponent::Dashboard->value, [
            'dashboard' => $dashboard,
            'filters' => new Map($values),
            'filterErrors' => new Map($errors),
            'optionLabels' => fn (): Map => $form->labels(array_values(array_filter($fields, fn (Field $field): bool => ! isset($errors[$field->name()]))), $values, Operation::Create),
            ...$header,
            ...$data,
            ...$navigation,
            ...self::icons($schema, $dashboard->headerActions, $header['actionStates'], $shown, $navigation),
        ]);
    }

    public function custom(Request $request): Response
    {
        $page = $this->resource->page;
        if (! $page instanceof CustomPage) {
            throw new LogicException($page::class.' names no component.');
        }
        if (Reload::isOfShared($request, $page->component())) {
            return Inertia::render($page->component());
        }
        $header = $this->header();

        return Inertia::render($page->component(), [
            'title' => $page->title(),
            'maxContentWidth' => $page->maxContentWidth(),
            'props' => fn (): object => (object) $page->props($request),
            ...$header,
            ...$this->navigationProps($page->title()),
            ...self::icons($header['headerActions'], $header['actionStates']),
        ]);
    }

    public function update(PageSave $save, PanelDefinition $panel, PageForm $data, RecordForm $form, RecordWriter $writer, FileSaves $files, EmailVerification $verification, ActivityRecorder $log): RedirectResponse
    {
        /** @var FormPage<Input> $page */
        $page = $save->page;
        $back = redirect($this->resources->url($save->resource, 'index'));
        [$holder, $record] = [$save->resource->parentResource(), $save->resource->parentRecord()];
        try {
            $run = function (FormPage $page) use ($save, $data, $form, $files, $log): array {
                $fields = $form->fields($save->resource, null);
                $mounted = $data->current($page, PageForm::key($save->resource), $fields, $save->version);
                $held = $mounted === null ? [] : InputClass::values($mounted);
                $values = $files->store($save->resource, $fields, $mounted === null ? new NoRecord : NoRecord::holding($held), $save->values());
                $input = InputClass::make($page->data(), [...$held, ...$values]);
                $toast = $page->submit($input);
                $changed = array_filter(InputClass::values($input), fn (mixed $value, string $name): bool => $mounted === null || $value !== ($held[$name] ?? null), ARRAY_FILTER_USE_BOTH);
                // A record's page writes the record, whose own entry the writer adds.
                if (! $page instanceof OfRecord) {
                    $log->savedPage($save->resource, $fields, $held, InputClass::values($input));
                }

                return [$toast, array_keys($changed), method_exists($page, 'redirectUrl') ? $page->redirectUrl($input) : null];
            };
            [$toast, $changed, $next] = $holder === null || $record === null
                ? DB::transaction(fn (): array => $run($page))
                : $writer->submit($save->resource, $holder, $record, fn (PageResource $held): array => $held->page instanceof FormPage ? $run($held->page) : throw new LogicException('The page saves nothing.'));
        } catch (StaleRecord $stale) {
            $stale->flash();

            return $back;
        }
        $user = Auth::user();
        if ($page::class === $panel->accounts->profile && $user instanceof Model) {
            $user->refresh();
            // The save took a new address, which nobody has verified.
            if ($verification->holds($user)) {
                $verification->send($user);
            }
        }
        if ($record === null) {
            Dispatch::event(new PageSaved($panel->id, $page::class, Auth::id(), $changed));
        }
        ($toast ?? Notification::make(Catalog::current()->message('resources.saved'))->status(Status::Success))->send();

        return is_string($next) ? redirect(SafeUrl::check($next)) : $back;
    }

    /** @return array<string, mixed> Of a page whose form places it where the user sees it. */
    private function aiAccess(ShownForm $shown, PanelDefinition $panel, Container $container): array
    {
        $user = Auth::user();

        return $user instanceof Model && $panel->programs->keepAccess() && array_any($this->resource->resolveForm()->layouts(), fn (Layout $layout): bool => $layout instanceof AiAccess && $layout->isSeen($shown))
            ? ['aiAccess' => fn (): AiAccessState => $container->make(AccountAccess::class)->own($user, $container->make(TokenOffer::class))]
            : [];
    }

    /** @return array{devices?: DevicesState} Of the profile alone. */
    private function devices(Request $request, ?Authenticatable $user, Container $container): array
    {
        $tenant = $container->make(CurrentTenant::class)->get();
        $panel = $container->make(PanelDefinition::class);
        $state = $user === null ? null : $container->make(Devices::class)->state($request, $user, $tenant === null ? $panel->url('devices') : $panel->tenantUrl($tenant, 'devices'));

        return $state === null ? [] : ['devices' => $state];
    }

    private function accountDeletion(AccountDeletion $deletion): AccountDeletionState
    {
        $user = Auth::user() ?? throw new AuthorizationException;

        return new AccountDeletionState(url($this->resources->url($this->resource, 'index')), denial: $deletion->denial($user) ?? Absent::Property);
    }

    /** @param \Halogen\Resource<Model> $holder */
    private function actionRecord(Resource $holder, Model $record): ActionRecord
    {
        $key = (string) RecordKey::of($record->getRouteKey());

        return new ActionRecord($holder->path(), $key, $this->values->title($holder, $record) ?? $key, $holder->modelLabel());
    }

    /** @return array{headerActions: list<ActionItem>, actionStates: Map<RecordActionState>, actionRecord?: ActionRecord, actionBadges?: DeferProp} */
    private function header(): array
    {
        $header = $this->actions->ofHeader($this->resource, HeaderPage::Index);
        [$holder, $record] = [$this->resource->parentResource(), $this->resource->parentRecord()];
        $states = $this->states->of($holder ?? $this->resource, $header->all(), $record);
        $badges = $this->states->badges($header->all(), $states);
        $shown = $this->actionSchema->header($holder ?? $this->resource, $header, $states);

        return [
            'headerActions' => $shown,
            'actionStates' => $states,
            ...($holder === null || $record === null || $shown === [] ? [] : ['actionRecord' => $this->actionRecord($holder, $record)]),
            ...($badges === null ? [] : ['actionBadges' => Inertia::defer($badges)]),
        ];
    }

    /** @return array<string, mixed> */
    private function navigationProps(string $title): array
    {
        $crumbs = $this->navigation->breadcrumbs($this->resource);
        [$holder, $record] = [$this->resource->parentResource(), $this->resource->parentRecord()];
        if ($holder !== null && $record !== null) {
            return ['breadcrumbs' => [...$crumbs, new Breadcrumb($title)], ...$this->tabs->props($holder, $record, $this->resource->declaredClass())];
        }

        return $crumbs === [] ? [] : ['breadcrumbs' => [...$crumbs, new Breadcrumb($title)], ...$this->navigation->clusterProps($this->resource)];
    }

    /** @return array{iconNodes?: Map<list<IconElement>>} */
    private static function icons(mixed ...$drawn): array
    {
        $icons = IconDrawings::in(...$drawn);

        return $icons === null ? [] : ['iconNodes' => $icons];
    }
}
