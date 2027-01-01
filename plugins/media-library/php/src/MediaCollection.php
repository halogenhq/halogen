<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\CurrentPanel;
use Halogen\Eloquent\Column;
use Halogen\Entries\ImageEntry;
use Halogen\Files\FileVisibility;
use Halogen\Files\NamedImage;
use Halogen\Form\CustomField;
use Halogen\Form\RuleKind;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Table\ImageColumn;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\JsonSchema\Types\Type;
use Illuminate\Support\Collection as Records;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileIsTooBig;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileNameNotAllowed;
use Spatie\MediaLibrary\MediaCollections\Exceptions\FileUnacceptableForCollection;
use Spatie\MediaLibrary\MediaCollections\FileAdder;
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
final class MediaCollection extends RelatedValue implements SearchesOptions
{
    /** One more than the field's window shows, which then says that there are more. */
    private const int MOST_FOUND = 51;

    private const int MOST_CHECKED = 500;

    /** The existing files that one save copies. */
    private const int MOST_COPIED = 500;

    private ?string $preview = null;

    private ?int $maxFiles = null;

    private ?int $maxSize = null;

    private ?FileVisibility $visibility = null;

    private bool $isReorderable = false;

    private bool $hasImageEditor = false;

    private bool $offersExisting = false;

    /** @var list<MediaProperty> */
    private array $properties = [];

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
     * Lets the user choose among the files of every record, and copies the chosen ones to this one. Only those whom the policy
     * of Spatie's `Media` lets open the Media page may.
     */
    public function existingMedia(): self
    {
        $this->offersExisting = true;

        return $this;
    }

    /**
     * The texts that the user gives each media, such as its alternative text and its credit.
     *
     * @param  list<MediaProperty>  $properties
     */
    public function properties(array $properties): self
    {
        $this->properties = $properties;

        return $this;
    }

    /**
     * The field that uploads, orders, renames, crops, describes and deletes the media.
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

    /** The previews of the media. Give it the field's `visibleFor()`. */
    public function column(string $name): ImageColumn
    {
        return ImageColumn::loaded($name, $this->images(...));
    }

    /** The previews of the media. Give it the field's `visibleFor()`. */
    public function entry(string $name): ImageEntry
    {
        return ImageEntry::loaded($name, $this->images(...));
    }

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        $links = new Links($this->visibility);
        $texts = $this->texts();

        return $this->held($records)->map(fn (Collection $media): array => array_values($media->map(fn (Media $one): array => array_filter([
            'uuid' => $one->uuid,
            'name' => $one->name,
            'fileName' => $one->file_name,
            'mimeType' => $one->mime_type,
            'size' => $one->size,
            'url' => $links->preview($one, $this->preview),
            'original' => $links->original($one),
            'crop' => Crop::of($one)?->toArray(),
            ...$texts->of($one->custom_properties, $one->mime_type),
        ], fn (mixed $value): bool => $value !== null))->all()));
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        $items = array_map(MediaItem::from(...), array_values($value));
        if (count(array_filter(array_column($items, 'existing'))) > self::MOST_COPIED) {
            throw ValidationException::withMessages([$check->field => __('Choose at most :count existing files.', ['count' => self::MOST_COPIED])]);
        }
        $held = $record === null ? new Records : $this->of($record);
        $texts = $this->texts();
        $sources = $this->sources($items);
        $kept = [];
        $chosen = [];
        $refused = [];
        foreach ($items as $at => $item) {
            $refusal = $item->problem() ?? match (true) {
                $item->upload !== null => $check->upload($item->upload) === null ? __('The file\'s upload is gone. Upload it again.') : null,
                $item->existing !== null => in_array($item->existing, $chosen, true) ? __('The file is chosen twice.') : $this->refusal($sources->get($item->existing)),
                ! $held->has((string) $item->uuid) || in_array($item->uuid, $kept, true) => __('The media isn\'t one of this record\'s collection.'),
                default => null,
            } ?? ($texts->isEmpty() ? null : $this->refusalOfTexts($texts, $item, $held->get((string) $item->uuid) ?? $sources->get((string) $item->existing), $check));
            $kept[] = $item->uuid;
            $chosen[] = $item->existing;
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
        $texts = $this->texts();
        $before = $held->map(fn (Media $media): string => $media->name)->all();
        $after = [];
        $items = array_map(MediaItem::from(...), array_values($value));
        foreach ($items as $at => $item) {
            // Another request may have deleted it since the check.
            if ($item->uuid !== null && ! $held->has($item->uuid)) {
                throw ValidationException::withMessages(["{$save->field}.{$at}" => __('The media isn\'t one of this record\'s collection.')]);
            }
        }
        // Before the deletions, since a chosen file may be one that this save takes out of the collection.
        $sources = $this->sources($items);
        $isChanged = false;
        // Before the new files, which Spatie's own limit of the collection counts beside these.
        foreach ($held->except(array_filter(array_column($items, 'uuid'))) as $media) {
            $isChanged = Files::delete($media) || $isChanged;
        }
        foreach ($items as $at => $item) {
            if ($item->uuid === null) {
                $item->upload === null ? $this->copy($record, $sources->get((string) $item->existing), $item, $at, $save) : $this->add($record, $item, $at, $save);
                $after[] = $item->name;
                $isChanged = true;

                continue;
            }
            /** @var Media $media */
            $media = $held->get($item->uuid);
            [$old, $new] = [$media->custom_properties, $texts->into($media->custom_properties, $media->mime_type, $item->texts)];
            [$crop, $cropped] = [Crop::of($media), $item->crop];
            $isCropChanged = $crop?->toArray() !== $cropped?->toArray();
            $media->fill(['name' => $item->name, 'order_column' => $at + 1]);
            if ($isCropChanged) {
                $media->manipulations = Crop::into($media->manipulations, $cropped);
            }
            if ($new !== $old) {
                $media->custom_properties = $new;
            }
            $before[$item->uuid] = self::logged($before[$item->uuid], $texts->changed($old, $new, $media->mime_type), $isCropChanged ? $crop : null);
            $after[] = self::logged($item->name, $texts->changed($new, $old, $media->mime_type), $isCropChanged ? $cropped : null);
            $isChanged = $media->isDirty() || $isChanged;
            $media->save();
        }
        $record->unsetRelation('media');

        return $isChanged ? new Change(array_values($before), $after) : null;
    }

    /** Copies the files, whose conversions are made again. */
    public function replicate(Model $source, Model $copy, Save $save): void
    {
        foreach ($this->of($source) as $media) {
            $this->removing($save, fn (string $uuid): Media => $media->copy(self::owner($copy), $this->name, $media->disk, fileAdderCallback: fn ($file) => $file->withProperties(['uuid' => $uuid])));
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
            ...($this->offersExisting ? ['existing' => $schema->string()->description('The UUID of a media of any record, whose file is copied.')] : []),
            'name' => $schema->string()->required(),
            'fileName' => $schema->string(),
            'mimeType' => $schema->string(),
            'size' => $schema->integer()->description('In bytes.'),
            'url' => $schema->string(),
            'original' => $schema->string(),
            'crop' => $schema->object(array_fill_keys(['x', 'y', 'width', 'height'], $schema->integer()))->description('In pixels of the original.'),
            ...$this->texts()->schema($schema),
        ]));
    }

    public function problems(): array
    {
        if ($this->owner === null) {
            return [];
        }

        return [...MediaProperty::problems($this->properties), ...array_keys(array_filter([
            "keeps media of {$this->owner}, which has none. Implement Spatie's HasMedia, with its InteractsWithMedia trait." => ! is_a($this->owner, HasMedia::class, true),
            "keeps the media collection [{$this->name}], which {$this->owner} doesn't add in registerMediaCollections()." => is_a($this->owner, HasMedia::class, true) && $this->definition() === null,
            'has maxFiles() below one.' => $this->maxFiles !== null && $this->maxFiles < 1,
            'has existingMedia() in a panel with tenants, and Spatie\'s table says of no media whose it is, so the field offers every tenant\'s. Call acrossTenants() of the MediaLibrary plugin where whoever may see the media may see them all.' => $this->offersExisting && self::plugin()?->sharesMedia() === false,
        ]))];
    }

    public function abilities(): array
    {
        return $this->offersExisting ? [['viewAny', Files::model()], ['view', Files::model()]] : [];
    }

    public function search(string $search): array
    {
        $like = '%'.strtr($search, ['!' => '!!', '%' => '!%', '_' => '!_']).'%';

        // The engine lowers both, since SQLite's `lower()` leaves the letters beyond ASCII as they are.
        return $this->options(fn (Builder $media) => $media->whereRaw("(lower(name) like lower(?) escape '!' or lower(file_name) like lower(?) escape '!')", [$like, $like]));
    }

    public function labels(array $values): array
    {
        return $this->options(fn (Builder $media) => $media->whereIn('uuid', array_filter(array_map(strtolower(...), $values), Str::isUuid(...))));
    }

    /**
     * The newest of the files that the collection takes, and that the user may copy.
     *
     * @param  callable(Builder<Media>): mixed  $narrow
     * @return list<Option>
     */
    private function options(callable $narrow): array
    {
        if (! $this->mayChoose()) {
            return [];
        }
        $types = $this->types();
        $found = Files::model()::query()->whereNotNull('uuid')
            ->when($types !== [], fn (Builder $media): Builder => $media->whereIn('mime_type', $types))
            ->when($this->maxSize !== null, fn (Builder $media): Builder => $media->where('size', '<=', $this->maxSize * 1024));
        $narrow($found);
        // Not the field's own visibility, since these are the files of other collections.
        $links = new Links;
        $texts = $this->texts();

        return array_values($found->latest((new (Files::model()))->getKeyName())->lazy(self::MOST_FOUND)->take(self::MOST_CHECKED)
            ->filter(fn (Media $media): bool => CurrentPanel::allows('view', $media))
            ->take(self::MOST_FOUND)
            ->map(function (Media $media) use ($links, $texts): Option {
                $option = Option::make($media->uuid, $media->name)->description($media->file_name);
                if (! $texts->isEmpty()) {
                    $option->props(['mimeType' => $media->mime_type, ...$texts->of($media->custom_properties, $media->mime_type)]);
                }
                $preview = $links->preview($media, $this->preview);

                return $preview === null ? $option : $option->image($preview);
            })->all());
    }

    /** Whether the user may choose among the files of every record, as on the Media page. */
    private function mayChoose(): bool
    {
        return $this->offersExisting && self::plugin()?->sharesMedia() === true && CurrentPanel::allows('viewAny', Files::model());
    }

    /**
     * The media that the items copy, by their UUIDs, of those that the user may.
     *
     * @param  list<MediaItem>  $items
     * @return Records<string, Media>
     */
    private function sources(array $items): Records
    {
        $uuids = array_values(array_filter(array_column($items, 'existing'), Str::isUuid(...)));
        if ($uuids === [] || ! $this->mayChoose()) {
            return new Records;
        }

        return Files::model()::query()->whereIn('uuid', $uuids)->get()->toBase()
            ->filter(fn (Media $media): bool => CurrentPanel::allows('view', $media))
            ->keyBy(fn (Media $media): string => strtolower($media->uuid));
    }

    private function refusal(?Media $source): ?string
    {
        $types = $this->types();

        return match (true) {
            $source === null => trans()->string('The file is gone, or isn\'t one that you may choose.'),
            $types !== [] && ! in_array($source->mime_type, $types, true) => trans()->string('The collection doesn\'t take this type of file.'),
            $this->maxSize !== null && $source->size > $this->maxSize * 1024 => trans()->string('The file is larger than the media library takes.'),
            default => null,
        };
    }

    /** The problem with the texts that the item, whose media or whose source is given, would have. */
    private function refusalOfTexts(MediaTexts $texts, MediaItem $item, ?Media $media, Check $check): ?string
    {
        $type = $media === null ? $check->upload((string) $item->upload)?->file()->getMimeType() : $media->mime_type;

        return $texts->problem($media->custom_properties ?? [], $type, $item->texts, $item->name);
    }

    /**
     * The media in the activity log, with what the save changed of it.
     *
     * @param  list<string>  $changes
     */
    private static function logged(string $name, array $changes, ?Crop $crop): string
    {
        $changes = $crop === null ? $changes : [...$changes, __('Cropped').": {$crop->width} × {$crop->height}, {$crop->x}, {$crop->y}"];

        return $changes === [] ? $name : "{$name} (".implode('; ', $changes).')';
    }

    private function texts(): MediaTexts
    {
        return new MediaTexts($this->properties, self::plugin()->contentLocales ?? []);
    }

    private static function plugin(): ?MediaLibrary
    {
        return app()->bound(MediaLibrary::class) ? app(MediaLibrary::class) : null;
    }

    private function add(Model $record, MediaItem $item, int $at, Save $save): void
    {
        $upload = $save->upload((string) $item->upload);
        $file = $upload->file();
        $this->adding($at, $save, fn (string $uuid): Media => self::owner($record)->addMedia($file->getPathname())->preservingOriginal()
            ->usingName($item->name)
            ->usingFileName(Files::nameOf($upload->name, $file->getMimeType()))
            ->setOrder($at + 1)
            ->withManipulations(Crop::into([], $item->crop))
            ->withCustomProperties($this->texts()->into([], $file->getMimeType(), $item->texts))
            ->withProperties(['uuid' => $uuid])
            ->toMediaCollection($this->name));
    }

    /** Copies the file with its custom properties. Its conversions are this collection's, so they are made again. */
    private function copy(Model $record, ?Media $source, MediaItem $item, int $at, Save $save): void
    {
        $refusal = $this->refusal($source);
        // Another request may have deleted it since the check, and Spatie would copy a file that is gone as an empty one.
        if ($source === null || $refusal !== null || ! Storage::disk($source->disk)->exists($source->getPathRelativeToRoot())) {
            throw ValidationException::withMessages(["{$save->field}.{$at}" => $refusal ?? __('The file is gone, or isn\'t one that you may choose.')]);
        }
        $this->adding($at, $save, fn (string $uuid): Media => $source->copy(
            self::owner($record),
            $this->name,
            fileName: Files::nameOf($source->file_name, $source->mime_type),
            fileAdderCallback: fn (FileAdder $file): FileAdder => $file
                ->usingName($item->name)
                ->setOrder($at + 1)
                ->withManipulations($item->crop === null ? $source->manipulations : Crop::into($source->manipulations, $item->crop))
                ->withCustomProperties($this->texts()->into($source->custom_properties, $source->mime_type, $item->texts))
                ->withProperties(['uuid' => $uuid]),
        ));
    }

    /**
     * Adds the item at the place, whose files go where the save fails. What the collection refuses of it is the field's error.
     *
     * @param  callable(string): Media  $add
     */
    private function adding(int $at, Save $save, callable $add): void
    {
        try {
            $this->removing($save, $add);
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
    private function removing(Save $save, callable $add): void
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
     * @return iterable<array-key, list<NamedImage>>
     */
    private function images(Collection $records): iterable
    {
        $links = new Links($this->visibility);

        $texts = $this->texts();

        return $this->held($records)->map(fn (Collection $media): array => array_values($media->map(function (Media $one) use ($links, $texts): NamedImage {
            [$name, $caption] = $texts->shown($one);

            return new NamedImage($name, $links->preview($one, $this->preview), $caption);
        })->all()));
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
            'existing' => $this->mayChoose(),
            ...$this->texts()->props(),
            'labels' => [
                'drop' => $limit === 1 ? __('Drop a file here, or') : __('Drop files here, or'),
                'browse' => __('browse'),
                'maxSize' => $limit === 1 ? __('up to :size') : __('up to :size each'),
                'maxFiles' => __('up to :count files'),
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
                'close' => __('Close'),
                'cropCancel' => __('Cancel'),
                'cropLoading' => __('Loading the image'),
                'cropFailed' => __('The image couldn\'t be read.'),
                'tooLarge' => __('The file is larger than :size.'),
                'wrongType' => __('The collection doesn\'t take this type of file.'),
                'tooMany' => __('The collection holds up to :count file.|The collection holds up to :count files.'),
                'failed' => __('The file couldn\'t be uploaded.'),
                'uploaded' => __(':name uploaded.'),
                'removed' => __(':name removed.'),
                'moved' => __(':name moved to place :position of :count.'),
                'existing' => $limit === 1 ? __('Choose an existing file') : __('Choose existing files'),
                'existingSearch' => __('Search by name'),
                'existingFound' => __('Files found: :count'),
                'existingNewest' => __('The newest :count file. Search for older ones.|The newest :count files. Search for older ones.'),
                'existingTooMany' => __('Choose up to :count file.|Choose up to :count files.'),
                'existingNone' => __('No files match.'),
                'existingFailed' => __('The files couldn\'t be loaded.'),
                'existingChosen' => __('Chosen: :count'),
                'existingAdd' => __('Add'),
                'existingCancel' => __('Cancel'),
                'existingAdded' => __(':name added.'),
                ...MediaTexts::labels(),
                'details' => __('Edit details of :name'),
                'detailsPlace' => __(':name, file :position of :count'),
                'detailsPrevious' => __('Previous'),
                'detailsNext' => __('Next'),
                'detailsDone' => __('Done'),
                'detailsCancel' => __('Cancel'),
                'detailsName' => __('Name'),
                'detailsForAll' => __('Use for all :count files'),
                'detailsUsedForAll' => __(':property used for all :count files.'),
                'noAlternativeText' => __('No alternative text'),
                'textMissing' => __(':property is missing'),
            ],
        ];
    }
}
