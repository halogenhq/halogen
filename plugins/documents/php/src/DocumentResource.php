<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\DeleteAction;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\RecordLink;
use Halogen\RecordLinks;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use SortDirection;
use WeakMap;

/**
 * The files that the plugin keeps for the open tenant, of every record. A record's own action makes one.
 *
 * @extends \Halogen\Resource<KeptDocument>
 */
#[Navigation(icon: Icon::Files)]
// An application may have documents of its own at `documents`.
#[Slug('generated-documents')]
final class DocumentResource extends Resource
{
    protected string $model = KeptDocument::class;

    /** @var WeakMap<KeptDocument, RecordLink> Of the files whose record the user may view. */
    private readonly WeakMap $records;

    public function __construct(private readonly Documents $plugin, private readonly KeptDocuments $kept)
    {
        $this->records = new WeakMap;
    }

    public function modelLabel(): string
    {
        return __('document');
    }

    public function pluralModelLabel(): string
    {
        return __('documents');
    }

    public function navigationLabel(): string
    {
        return __('Documents');
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    /** `query()` keeps the list to the tenant that a file was made under. */
    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    public function recordTitle(Columns $document): Column
    {
        return $document->name;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('tenant', $this->kept->tenantKey())->with('lastSend')->afterQuery($this->nameRecords(...));
    }

    public function form(Columns $document): Form
    {
        return Form::make([]);
    }

    public function table(Columns $document): Table
    {
        $labels = array_map(fn (Document $one): string => $one->defined()->label, $this->plugin->all());

        return Table::make([
            TextColumn::make($document->name)->label(__('Name'))->searchable()->sortable(),
            TextColumn::computed('label', fn (KeptDocument $one): string => $labels[$one->document] ?? $one->document)->label(__('Document'))->badge(),
            TextColumn::computed('record', fn (KeptDocument $one): string => $this->record($one)->title ?? $one->record_type)->label(__('Record'))
                ->descriptionUsing(fn (KeptDocument $one): string => $this->record($one)->modelLabel ?? $one->record_key)
                ->urlUsing(fn (KeptDocument $one): ?string => $this->record($one)?->url),
            TextColumn::make($document->version)->label(__('Version'))->numeric(),
            TextColumn::make($document->size)->label(__('Size'))->divideBy(1000)->numeric(1)->suffix(' kB')->toggleableHiddenByDefault(),
            TextColumn::make($document->created_at)->label(__('Made'))->since()->descriptionUsing(fn (KeptDocument $one): ?string => $one->made_by),
            TextColumn::computed('sent_to', fn (KeptDocument $one): ?string => $one->lastSend?->recipient)->label(__('Last sent to'))->placeholder(__('Not sent'))->toggleable(),
            TextColumn::computed('sent_at', fn (KeptDocument $one): mixed => $one->lastSend?->created_at)->label(__('Sent'))->since()->toggleableHiddenByDefault(),
        ])
            ->filters([
                SelectFilter::make($document->document)->label(__('Document'))->options($labels),
                DateFilter::make($document->created_at)->label(__('Made')),
            ])
            ->defaultSort($document->id, SortDirection::Descending)
            ->recordActions([OpenKeptDocument::class, EmailKeptDocument::class, DeleteAction::make()])
            // A document is a record's own paper, so the page deletes one at a time.
            ->toolbarActions([])
            ->emptyStateHeading(__('No documents'))
            ->emptyStateDescription(__('A document that the panel keeps comes here once someone opens it.'))
            ->emptyStateIcon(Icon::Files)
            ->paginated([25, 50, 100]);
    }

    public function deleteRecord(Model $record): bool
    {
        return $record->forget();
    }

    /** @param  Collection<int, KeptDocument>  $page */
    private function nameRecords(Collection $page): void
    {
        foreach ($page->groupBy('record_type') as $type => $files) {
            $links = app(RecordLinks::class)->of((string) $type, $files->pluck('record_key')->unique()->values()->all());
            foreach ($files as $file) {
                if (isset($links[$file->record_key])) {
                    $this->records[$file] = $links[$file->record_key];
                }
            }
        }
    }

    private function record(KeptDocument $file): ?RecordLink
    {
        return $this->records[$file] ?? null;
    }
}
