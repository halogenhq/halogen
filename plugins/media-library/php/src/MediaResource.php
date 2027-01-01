<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\DeleteAction;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Files\NamedImage;
use Halogen\Form\Form;
use Halogen\RecordLink;
use Halogen\RecordLinks;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\ImageColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use SortDirection;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use WeakMap;

/**
 * The media of every collection of every record. A record's form adds them.
 *
 * @extends \Halogen\Resource<Media>
 */
#[Navigation(icon: Icon::Images)]
// An application may have a resource of its own at `media`.
#[Slug('media-library')]
final class MediaResource extends Resource
{
    /** @var WeakMap<Media, RecordLink> Of the media whose record the user may view. */
    private readonly WeakMap $owners;

    public function __construct(private readonly MediaLibrary $plugin)
    {
        $this->model = Files::model();
        $this->owners = new WeakMap;
    }

    public function modelLabel(): string
    {
        return __('media');
    }

    public function pluralModelLabel(): string
    {
        return __('media');
    }

    public function navigationLabel(): string
    {
        return __($this->plugin->navigationLabel ?? 'Media');
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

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

    public function recordTitle(Columns $media): Column
    {
        return $media->name;
    }

    public function query(Builder $query): Builder
    {
        return $query->afterQuery($this->nameOwners(...));
    }

    public function form(Columns $media): Form
    {
        return Form::make([]);
    }

    public function table(Columns $media): Table
    {
        $table = Table::make([
            ImageColumn::loaded('preview', $this->previews(...))->label(__('Image'))->square()->imageSize(40),
            TextColumn::make($media->name)->label(__('Name'))->description($media->file_name)->searchable()->sortable(),
            TextColumn::computed('owner', fn (Media $one): string => $this->owner($one)->title ?? $one->model_type)->label(__('Owner'))
                ->descriptionUsing(fn (Media $one): string => $this->owner($one)->modelLabel ?? (string) $one->model_id)
                ->urlUsing(fn (Media $one): ?string => $this->owner($one)?->url),
            TextColumn::make($media->collection_name)->label(__('Collection'))->badge(),
            TextColumn::computed('kind', MediaKind::of(...))->label(__('Type'))->badge(),
            TextColumn::make($media->size)->label(__('Size'))->divideBy(1000)->numeric(1)->suffix(__(' kB')),
            TextColumn::computed('conversions', fn (Media $one): array => array_keys(array_filter($one->generated_conversions)))->label(__('Conversions'))->badge()->placeholder(__('None'))->toggleableHiddenByDefault(),
            // @phpstan-ignore property.notFound (Of Spatie's migration.)
            TextColumn::make($media->created_at)->label(__('Added'))->since(),
        ])
            ->searchable([$media->file_name, ...array_map(fn (string $path): Column => new Column($this->model, $path), $this->plugin->texts()->paths())])
            ->filters([
                SelectFilter::make($media->model_type)->label(__('Owner'))->optionsUsing(fn (): array => $this->held('model_type')),
                SelectFilter::make($media->collection_name)->label(__('Collection'))->optionsUsing(fn (): array => $this->held('collection_name')),
                SelectFilter::query('kind')->label(__('Type'))->options(array_combine(array_column(MediaKind::cases(), 'value'), array_map(fn (MediaKind $kind): string => $kind->label(), MediaKind::cases())))
                    ->queryUsing(fn (Builder $query, array $kinds) => MediaKind::from($kinds[0])->narrow($query)),
                ...($this->plugin->texts()->hasAlternativeText() ? [
                    TernaryFilter::query('has_alternative_text')->label(__('Alternative text'))->trueLabel(__('With alternative text'))->falseLabel(__('Without alternative text'))
                        ->queryUsing(fn (Builder $query, bool $isDescribed) => $this->plugin->texts()->narrow($query, $isDescribed)),
                ] : []),
            ])
            ->defaultSort($media->id, SortDirection::Descending)
            ->recordActions([DownloadMedia::class, EditMedia::class, RegenerateConversions::class, DeleteAction::make()])
            ->emptyStateHeading(__('No media'))
            ->emptyStateDescription(__('The media that a record\'s form uploads show here.'))
            ->emptyStateIcon(Icon::Images);

        return $this->plugin->texts()->isEmpty() ? $table : $table->searchPlaceholder(__('Search names and texts'));
    }

    public function deleteRecord(Model $record): bool
    {
        return Files::delete($record);
    }

    /** @param  Collection<int, Media>  $page */
    private function nameOwners(Collection $page): void
    {
        foreach ($page->groupBy('model_type') as $type => $media) {
            $owners = app(RecordLinks::class)->of((string) $type, $media->pluck('model_id')->unique()->all());
            foreach ($media as $one) {
                if (isset($owners[$one->model_id])) {
                    $this->owners[$one] = $owners[$one->model_id];
                }
            }
        }
    }

    private function owner(Media $media): ?RecordLink
    {
        return $this->owners[$media] ?? null;
    }

    /**
     * @param  Collection<int, Media>  $page
     * @return iterable<array-key, list<NamedImage>>
     */
    private function previews(Collection $page): iterable
    {
        $links = new Links;
        $texts = $this->plugin->texts();

        return $page->toBase()->mapWithKeys(fn (Media $media): array => [$media->id => [new NamedImage($texts->shown($media)[0], $links->preview($media, $this->plugin->preview))]]);
    }

    /** @return array<string> The values of the column that the media have, each its own label. */
    private function held(string $column): array
    {
        return $this->model::query()->distinct()->orderBy($column)->pluck($column, $column)->all();
    }
}
