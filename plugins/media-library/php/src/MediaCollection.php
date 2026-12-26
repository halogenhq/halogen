<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Files\FileVisibility;
use Halogen\Form\CustomField;
use Halogen\Form\RuleKind;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\Table\CustomColumn;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\JsonSchema\Types\Type;
use Illuminate\Support\Collection as Records;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileIsTooBig;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileNameNotAllowed;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileUnacceptableForCollection;
use Spatie\MediaLibrary\MediaCollections\MediaCollection as Definition;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Throwable;

/**
 * A media collection of a model, for a field, a column and an entry:
 *
 *     MediaCollection::make('photos')->preview('thumb')->reorderable()->input($meetup->input('photos'))
 *
 * The model's `registerMediaCollections()` says which files it takes, how many and on which disk.
 *
 * @extends RelatedValue<Model, array<array<string, mixed>>>
 */
final class MediaCollection extends RelatedValue
{
    private ?string $preview = null;

    private ?int $maxFiles = null;

    private ?int $maxSize = null;

    private ?FileVisibility $visibility = null;

    private bool $isReorderable = false;

    private bool $hasImageEditor = false;

    /** @var class-string|null The model of the field's record. */
    private ?string $owner = null;

    private function __construct(private readonly string $name) {}

    public static function make(string $name): self
    {
        return new self($name);
    }

    /** Previews each media with the conversion once it exists, and before then with the original of an image. */
    public function preview(string $conversion): self
    {
        $this->preview = $conversion;

        return $this;
    }

    /** Holds at most this many media, below the model's own `onlyKeepLatest()`. */
    public function maxFiles(int $files): self
    {
        $this->maxFiles = $files;

        return $this;
    }

    /** Spatie's `max_file_size` and PHP's own limits hold too. */
    public function maxSize(int $kilobytes): self
    {
        $this->maxSize = $kilobytes;

        return $this;
    }

    /** By default the media of the disk named `public` are public, and those of any other are private. */
    public function visibility(FileVisibility $visibility): self
    {
        $this->visibility = $visibility;

        return $this;
    }

    public function reorderable(): self
    {
        $this->isReorderable = true;

        return $this;
    }

    /** Lets the user crop an image, for its conversions. The original stays whole. */
    public function imageEditor(): self
    {
        $this->hasImageEditor = true;

        return $this;
    }

    /**
     * The field that uploads, orders, renames, crops and deletes the media.
     *
     * @param  Column<Model, mixed>  $column  An `input()`, since no column of the record holds them.
     */
    public function input(Column $column): CustomField
    {
        $this->owner = $column->model();
        $limit = $this->limit();
        $rules = FileRules::make()->acceptedFileTypes(...$this->types());
        $field = CustomField::related($column, $this, MediaLibrary::UPLOAD)->props($this->props($limit))
            ->uploads($this->maxSize === null ? $rules : $rules->maxSize($this->maxSize));

        return $limit === null ? $field : $field->rules(["max:{$limit}"])->validationMessage(RuleKind::Max, $limit === 1
            ? __('The :attribute field holds at most one file.')
            : __('The :attribute field holds at most :count files.', ['count' => $limit]));
    }

    /** The media as thumbnails. Give it the field's `visibleFor()`. */
    public function column(string $name, ?int $limit = null): CustomColumn
    {
        return CustomColumn::loaded($name, MediaLibrary::THUMBNAILS, fn (Collection $records): iterable => $this->thumbnails($records, $limit));
    }

    /** The media as thumbnails. Give it the field's `visibleFor()`. */
    public function entry(string $name): CustomEntry
    {
        return CustomEntry::loaded($name, MediaLibrary::THUMBNAILS, fn (Collection $records): iterable => $this->thumbnails($records));
    }

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        $links = new Links($this->visibility);

        return $this->held($records)->map(fn (Collection $media): array => array_values($media->map(fn (Media $one): array => array_filter([
            'uuid' => $one->uuid,
            'name' => $one->name,
            'fileName' => $one->file_name,
            'mimeType' => $one->mime_type,
            'size' => $one->size,
            'url' => $links->preview($one, $this->preview),
            'original' => $links->original($one),
            'crop' => Crop::of($one)?->toArray(),
        ], fn (mixed $value): bool => $value !== null))->all()));
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        $held = $record === null ? new Records : $this->of($record);
        $kept = [];
        $refused = [];
        foreach (array_map(MediaItem::from(...), array_values($value)) as $at => $item) {
            $refusal = $item->problem() ?? match (true) {
                $item->upload !== null => $check->upload($item->upload) === null ? __('The file\'s upload is gone. Upload it again.') : null,
                ! $held->has((string) $item->uuid) || in_array($item->uuid, $kept, true) => __('The media isn\'t one of this record\'s collection.'),
                default => null,
            };
            $kept[] = $item->uuid;
            if ($refusal !== null) {
                $refused["{$check->field}.{$at}"] = $refusal;
            }
        }
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = $this->of($record);
        $before = array_values($held->map(fn (Media $media): string => $media->name)->all());
        $items = array_map(MediaItem::from(...), array_values($value));
        foreach ($items as $at => $item) {
            // Another request may have deleted it since the check.
            if ($item->uuid !== null && ! $held->has($item->uuid)) {
                throw ValidationException::withMessages(["{$save->field}.{$at}" => __('The media isn\'t one of this record\'s collection.')]);
            }
        }
        $isChanged = false;
        // Before the new files, which Spatie's own limit of the collection counts beside these.
        foreach ($held->except(array_filter(array_column($items, 'uuid'))) as $media) {
            $isChanged = Files::delete($media) || $isChanged;
        }
        foreach ($items as $at => $item) {
            if ($item->upload !== null) {
                $this->add($record, $item, $at, $save);
                $isChanged = true;

                continue;
            }
            /** @var Media $media */
            $media = $held->get((string) $item->uuid);
            $media->fill(['name' => $item->name, 'order_column' => $at + 1]);
            if (Crop::of($media)?->toArray() !== $item->crop?->toArray()) {
                $media->manipulations = Crop::into($media->manipulations, $item->crop);
            }
            $isChanged = $media->isDirty() || $isChanged;
            $media->save();
        }
        $record->unsetRelation('media');

        return $isChanged ? new Change($before, array_column($items, 'name')) : null;
    }

    /** Copies the files, whose conversions are made again. */
    public function replicate(Model $source, Model $copy, Save $save): void
    {
        foreach ($this->of($source) as $media) {
            $this->undoing($copy, $save, fn (string $uuid): Media => $media->copy(self::owner($copy), $this->name, $media->disk, fileAdderCallback: fn ($file) => $file->withProperties(['uuid' => $uuid])));
        }
    }

    /** Neither the order of a media's keys nor its links, which each read signs again, are a change. */
    public function version(mixed $value): mixed
    {
        return array_map(fn (mixed $item): array => MediaItem::from($item)->version(), $value);
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->object([
            'uuid' => $schema->string()->description('A media that the collection keeps. One that a write leaves out is deleted.'),
            'upload' => $schema->string()->description('The token of a file that the panel\'s form uploaded.'),
            'name' => $schema->string()->required(),
            'fileName' => $schema->string(),
            'mimeType' => $schema->string(),
            'size' => $schema->integer()->description('In bytes.'),
            'url' => $schema->string(),
            'original' => $schema->string(),
            'crop' => $schema->object(array_fill_keys(['x', 'y', 'width', 'height'], $schema->integer()))->description('In pixels of the original.'),
        ]));
    }

    public function problems(): array
    {
        if ($this->owner === null) {
            return [];
        }

        return array_keys(array_filter([
            "keeps media of {$this->owner}, which has none. Implement Spatie's HasMedia, with its InteractsWithMedia trait." => ! is_a($this->owner, HasMedia::class, true),
            "keeps the media collection [{$this->name}], which {$this->owner} doesn't add in registerMediaCollections()." => is_a($this->owner, HasMedia::class, true) && $this->definition() === null,
            'has maxFiles() below one.' => $this->maxFiles !== null && $this->maxFiles < 1,
        ]));
    }

    private function add(Model $record, MediaItem $item, int $at, Save $save): void
    {
        $upload = $save->upload((string) $item->upload);
        $file = $upload->file();
        try {
            $this->undoing($record, $save, fn (string $uuid): Media => self::owner($record)->addMedia($file->getPathname())->preservingOriginal()
                ->usingName($item->name)
                ->usingFileName(Files::nameOf($upload->name, $file))
                ->setOrder($at + 1)
                ->withManipulations(Crop::into([], $item->crop))
                ->withProperties(['uuid' => $uuid])
                ->toMediaCollection($this->name));
        } catch (FileUnacceptableForCollection|FileIsTooBig|FileNameNotAllowed $refusal) {
            throw ValidationException::withMessages(["{$save->field}.{$at}" => match ($refusal::class) {
                FileIsTooBig::class => __('The file is larger than the media library takes.'),
                FileNameNotAllowed::class => __('The file\'s name isn\'t one that the collection takes.'),
                default => __('The collection doesn\'t take this type of file.'),
            }]);
        }
    }

    /**
     * Adds a media whose files go where the save fails, in the adding itself too, as in a conversion that isn't queued.
     *
     * @param  callable(string): Media  $add
     */
    private function undoing(Model $record, Save $save, callable $add): void
    {
        $uuid = (string) Str::uuid();
        try {
            $media = $add($uuid);
        } catch (Throwable $failure) {
            $media = rescue(fn (): ?Media => Files::model()::query()->where('uuid', $uuid)->first(), report: false);

            throw $failure;
        } finally {
            if (isset($media)) {
                $save->onRollback(fn () => Files::remove($media));
            }
        }
    }

    /** @return Records<string, Media> By UUID, in their order. */
    private function of(Model $record): Records
    {
        // An Eloquent collection's except() goes by the models' own keys.
        return ($this->held(new Collection([$record]))->first() ?? new Collection)->toBase()->keyBy(fn (Media $media): string => strtolower($media->uuid));
    }

    /**
     * The collection's media of each record, by the record's key. One without a UUID, of a release of Spatie's before 8, is
     * left alone.
     *
     * @param  Collection<int, covariant Model>  $records
     * @return Records<array-key, Collection<int, Media>>
     */
    private function held(Collection $records): Records
    {
        $bare = new Collection(array_values($records->map(fn (Model $record): Model => $record->withoutRelations())->all()));

        return $bare->load(['media' => fn (Relation $media) => $media->where('collection_name', $this->name)->whereNotNull('uuid')->orderBy('order_column')->orderBy($media->getRelated()->getKeyName())])
            ->toBase()
            ->mapWithKeys(fn (Model $record): array => [$record->getKey() => $record->getRelation('media')]);
    }

    /**
     * @param  Collection<int, covariant Model>  $records
     * @return iterable<array-key, list<array{url: string|null, name: string}>>
     */
    private function thumbnails(Collection $records, ?int $limit = null): iterable
    {
        $links = new Links($this->visibility);

        return $this->held($records)->map(fn (Collection $media): array => array_values($media->take($limit ?? $media->count())
            ->map(fn (Media $one): array => ['url' => $links->preview($one, $this->preview), 'name' => $one->name])->all()));
    }

    private static function owner(Model $record): Model&HasMedia
    {
        return $record instanceof HasMedia ? $record : throw new LogicException($record::class.' has no media.');
    }

    private function definition(): ?Definition
    {
        return $this->owner !== null && is_a($this->owner, HasMedia::class, true) ? (new $this->owner)->getMediaCollection($this->name) : null;
    }

    private function limit(): ?int
    {
        $limits = array_filter([$this->maxFiles, $this->definition()?->collectionSizeLimit], is_int(...));

        return $limits === [] ? null : min($limits);
    }

    /** @return list<string> */
    private function types(): array
    {
        return array_values(array_filter($this->definition()->acceptsMimeTypes ?? [], is_string(...)));
    }

    /** @return array<string, mixed> */
    private function props(?int $limit): array
    {
        $types = $this->types();
        $isOfImages = $types === [] || array_any($types, fn (string $type): bool => str_starts_with($type, 'image/'));

        return [
            'collection' => $this->name,
            'maxFiles' => $limit,
            'acceptedFileTypes' => $types,
            'maxSize' => $this->maxSize,
            'image' => $isOfImages,
            'preview' => $this->preview,
            'reorderable' => $this->isReorderable,
            'editable' => $this->hasImageEditor && $isOfImages,
            'labels' => [
                'drop' => $limit === 1 ? __('Drop a file here, or choose one.') : __('Drop files here, or choose them.'),
                'maxSize' => __('Up to :size each.'),
                'rename' => __('Name of :name'),
                'uploading' => __('Uploading :name'),
                'remove' => __('Remove :name'),
                'moveUp' => __('Move :name up'),
                'moveDown' => __('Move :name down'),
                'crop' => __('Crop :name'),
                'cropped' => __('Cropped'),
                'cropHelp' => __('Drag the selection or its corners, or give its place in pixels of the original.'),
                'cropLeft' => __('Left'),
                'cropTop' => __('Top'),
                'cropWidth' => __('Width'),
                'cropHeight' => __('Height'),
                'cropApply' => __('Apply'),
                'cropRemove' => __('Remove the crop'),
                'cropCancel' => __('Cancel'),
                'cropLoading' => __('Loading the image'),
                'cropFailed' => __('The image couldn\'t be read.'),
                'tooLarge' => __('The file is larger than :size.'),
                'wrongType' => __('The collection doesn\'t take this type of file.'),
                'tooMany' => __('The collection holds no more files.'),
                'failed' => __('The file couldn\'t be uploaded.'),
                'uploaded' => __(':name uploaded.'),
                'removed' => __(':name removed.'),
                'moved' => __(':name moved to place :position of :count.'),
            ],
        ];
    }
}
