<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Page as HeaderPage;
use Halogen\CustomPage;
use Halogen\Events\PageSaved;
use Halogen\FormPage;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\Catalog;
use Halogen\Http\PageForm;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\Http\PageSave;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\StaleRecord;
use Halogen\Http\SubNavigation;
use Halogen\I18n\Words;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionItem;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\Conflict;
use Halogen\Schema\EntryStates;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Page as Schema;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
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
        #[RouteParameter('resource')] string $resource,
    ) {
        $found = $resources->get($resource);
        $this->resource = $found instanceof PageResource ? $found : throw new LogicException("{$resource} is no page.");
    }

    public function show(RecordForm $form, PageForm $data, RecordEntries $entries): Response
    {
        $page = $this->resource->page;
        if (! $page instanceof Page) {
            throw new LogicException($page::class.' shows no form.');
        }
        $answer = $page instanceof FormPage ? $this->access->inspect($this->resource, 'update') : null;
        $isSubmitted = $answer?->allowed() ?? false;
        // Read before the data, so that a save in between shows as a conflict and never as this version.
        $version = $isSubmitted && ! $page instanceof OfRecord ? $page->version() : null;
        $mounted = $page->mount();
        if ($isSubmitted && $page instanceof OfRecord) {
            $version = self::versionOf($mounted);
        }
        $fields = $form->fields($this->resource, null);
        $shown = $this->actionSchema->form($this->resource, $fields, null);
        $states = $mounted === null ? new EntryStates(new Map, new Map) : $entries->input($shown, $this->resource->resolveForm()->entries(), $mounted);
        $record = $mounted === null ? null : [...$states->values->entries, ...$data->shown($fields, $mounted), ...($version === null ? [] : ['version' => $version])];
        $formActions = $isSubmitted ? $this->states->of($this->resource, $this->actions->ofForm($this->resource, $shown, $this->resource->operation())->all(), null) : new Map;
        $header = $this->header();
        $schema = new Schema(
            form: $this->resource->resolveForm()->toSchema($shown),
            slug: $this->resource->path(),
            title: $page->title(),
            headerActions: $header['headerActions'] ?: Absent::Property,
            maxContentWidth: $page->maxContentWidth() ?? Absent::Property,
            subheading: $page->subheading() ?? Absent::Property,
            submit: $isSubmitted ?: Absent::Property,
            submitDenial: $answer !== null && $answer->denied() ? ActionStates::reason($answer) ?? Words::text('This action is unauthorized.') : Absent::Property,
            submitLabel: $isSubmitted && $page instanceof FormPage ? $page->submitLabel() ?? Absent::Property : Absent::Property,
        );
        unset($header['headerActions']);
        $drawn = $states->iconNodes;
        $above = $this->navigationProps($page->title());
        $icons = [...IconDrawings::in($schema, $formActions, $header['actionStates'], $above['subNavigation'] ?? [])->entries ?? [], ...$drawn instanceof Map ? $drawn->entries : []];

        return Inertia::render(PageComponent::PagesShow->value, [
            'page' => $schema,
            ...($record === null ? [] : ['record' => $record]),
            'optionLabels' => fn (): Map => $mounted === null ? $form->optionLabels($fields, null) : $form->labels($fields, $data->stored($fields, $mounted)),
            'formActions' => $formActions,
            'isProfile' => false,
            'headerWidgets' => [],
            'footerWidgets' => [],
            'downloadUrls' => new Map,
            'entryUrls' => $states->urls,
            'fileUrls' => new Map,
            ...$header,
            ...$above,
            ...$icons === [] ? [] : ['iconNodes' => new Map($icons)],
        ]);
    }

    public function custom(Request $request): Response
    {
        $page = $this->resource->page;
        if (! $page instanceof CustomPage) {
            throw new LogicException($page::class.' names no component.');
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

    public function update(Request $request, PageSave $save, PanelDefinition $panel, PageForm $data, RecordForm $form, RecordWriter $writer): RedirectResponse
    {
        /** @var FormPage<Input> $page */
        $page = $save->page;
        $back = redirect($this->resources->url($save->resource, 'index'));
        [$holder, $record] = [$save->resource->parentResource(), $save->resource->parentRecord()];
        try {
            $run = function (FormPage $page) use ($request, $save, $data, $form): array {
                $version = $request->input('version');
                $isCompared = is_string($version) && $version !== '';
                $current = $isCompared && ! $page instanceof OfRecord ? $page->version() : null;
                $mounted = $page->mount();
                if ($isCompared && $page instanceof OfRecord) {
                    $current = self::versionOf($mounted);
                }
                if ($current !== null && ! hash_equals($current, $version)) {
                    $fields = $form->fields($save->resource, null);
                    throw new StaleRecord(new Conflict(new Map($mounted === null ? [] : $data->shown($fields, $mounted)), $current));
                }
                $held = $mounted === null ? [] : InputClass::values($mounted);
                $input = InputClass::make($page->data(), [...$held, ...$save->values]);
                $toast = $page->submit($input);
                $changed = array_filter(InputClass::values($input), fn (mixed $value, string $name): bool => $mounted === null || $value !== ($held[$name] ?? null), ARRAY_FILTER_USE_BOTH);

                return [$toast, array_keys($changed)];
            };
            [$toast, $changed] = $holder === null || $record === null
                ? DB::transaction(fn (): array => $run($page))
                : $writer->submit($save->resource, $holder, $record, fn (PageResource $held): array => $held->page instanceof FormPage ? $run($held->page) : throw new LogicException('The page saves nothing.'));
        } catch (StaleRecord $stale) {
            Inertia::flash('conflict', json_decode((string) json_encode($stale->conflict, JSON_THROW_ON_ERROR), true));

            return $back;
        }
        if ($record === null) {
            event(new PageSaved($panel->id, $page::class, Auth::id(), $changed));
        }
        ($toast ?? Notification::make(Catalog::current()->message('resources.saved'))->status(Status::Success))->send();

        return $back;
    }

    /** The version of a record's page is what it shows, so that a save of the record's other fields overtakes nothing. */
    private static function versionOf(?Input $mounted): string
    {
        return substr(hash_hmac('sha256', serialize($mounted === null ? [] : InputClass::values($mounted)), config()->string('app.key')), 0, 16);
    }

    /** @return array{headerActions: list<ActionItem>, actionStates: Map<RecordActionState>, actionBadges?: DeferProp} */
    private function header(): array
    {
        $header = $this->actions->ofHeader($this->resource, HeaderPage::Index);
        $states = $this->states->of($this->resource, $header->all(), null);
        $badges = $this->states->badges($header->all(), $states);

        return [
            'headerActions' => $this->actionSchema->of($this->resource, $header),
            'actionStates' => $states,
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
