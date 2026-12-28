<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\AcceptedTypes;
use Halogen\Files\FileStorage;
use Halogen\Files\HoldsFiles;
use Halogen\Files\KeepsFiles;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\AspectRatio;
use Halogen\Schema\FileUpload as Schema;
use Halogen\Schema\ImageDimensions;
use Halogen\Schema\PanelLayout;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\File;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use InvalidArgumentException;

/**
 * Uploads each file as the user chooses it, and keeps its path once they save. A text column holds one file, and a column
 * that the model casts to an array holds a list.
 */
final class FileUpload extends Field implements HoldsFiles
{
    use KeepsFiles, TakesNull;

    private const string SQUARE = '1:1';

    private const int AVATAR_WIDTH = 500;

    private string $directory = '';

    private bool $isImage = false;

    /** @var list<string> */
    private array $acceptedFileTypes = [];

    private ?int $minSize = null;

    private ?int $maxSize = null;

    private ?ImageDimensions $dimensions = null;

    private ?AspectRatio $aspectRatio = null;

    private ?int $minFiles = null;

    private ?int $maxFiles = null;

    private ?int $maxParallelUploads = null;

    private bool $isAvatar = false;

    private bool $hasImageEditor = false;

    private bool $hasCircleCropper = false;

    /** @var list<AspectRatio> */
    private array $editorAspectRatios = [];

    private ?AspectRatio $cropTo = null;

    private ?int $resizeTo = null;

    private bool $isReorderable = false;

    private bool $hasReorderingButtons = true;

    private bool $appendsFiles = false;

    private bool $hasPreviews = true;

    private bool $isDeletable = true;

    private bool $takesPaste = true;

    private ?PanelLayout $layout = null;

    /** @internal */
    public private(set) bool $isDownloadable = false;

    /** @internal */
    public private(set) bool $isOpenable = false;

    /** @internal */
    public private(set) bool $keepsFilesOfDeletedRecord = false;

    /**
     * @internal
     *
     * @var Column<Model|Input, mixed>|null
     */
    public private(set) ?Column $names = null;

    /** @var (Closure(string): string)|null */
    private ?Closure $fileName = null;

    /** @param Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(Column $column): self
    {
        $field = new self($column);

        return $field->isList() ? $field->setDefault([]) : $field;
    }

    /** The directory of the disk that a save stores the files in, each under a random name of its own. */
    public function directory(string $directory): self
    {
        $this->directory = trim($directory, '/');

        return $this;
    }

    /** Takes images alone, which the field previews. An SVG is none, since it may hold a script. */
    public function image(): self
    {
        $this->isImage = true;

        return $this;
    }

    /** Takes one square portrait, which the browser crops and scales down. */
    public function avatar(): self
    {
        $this->isAvatar = true;

        return $this->imageAspectRatio(self::SQUARE)->automaticallyCropTo(self::SQUARE)->automaticallyResizeToWidth(self::AVATAR_WIDTH);
    }

    /** Lets the user crop, turn and flip an image before it uploads. */
    public function imageEditor(): self
    {
        $this->hasImageEditor = true;

        return $this->image();
    }

    /** The shapes that the image editor offers, as in `'16:9'`. */
    public function imageEditorAspectRatios(string ...$ratios): self
    {
        $this->editorAspectRatios = array_map(self::ratio(...), array_values($ratios));

        return $this->imageEditor();
    }

    /** Crops a circle in the image editor, whose corners stay transparent. */
    public function circleCropper(): self
    {
        $this->hasCircleCropper = true;

        return $this->imageEditor();
    }

    /** Crops an image about its middle to this shape, as in `'16:9'`, before it uploads. */
    public function automaticallyCropTo(string $ratio): self
    {
        $this->cropTo = self::ratio($ratio);

        return $this->image();
    }

    /** Scales a wider image down to so many pixels before it uploads. */
    public function automaticallyResizeToWidth(int $pixels): self
    {
        $this->resizeTo = $pixels;

        return $this->image();
    }

    /** MIME types such as `application/pdf` and `image/*`, or extensions such as `pdf`. The server reads the type from the file's content. */
    public function acceptedFileTypes(string ...$types): self
    {
        $this->acceptedFileTypes = array_values($types);

        return $this;
    }

    public function minSize(int $kilobytes): self
    {
        $this->minSize = $kilobytes;

        return $this;
    }

    /** PHP's own `upload_max_filesize` and `post_max_size` come first. */
    public function maxSize(int $kilobytes): self
    {
        $this->maxSize = $kilobytes;

        return $this;
    }

    /** The bounds of an image, in pixels. */
    public function imageDimensions(?int $minWidth = null, ?int $maxWidth = null, ?int $minHeight = null, ?int $maxHeight = null): self
    {
        $this->dimensions = new ImageDimensions($maxHeight ?? Absent::Property, $maxWidth ?? Absent::Property, $minHeight ?? Absent::Property, $minWidth ?? Absent::Property);

        return $this->image();
    }

    /** Refuses an image of another shape than this one, as in `'16:9'`. */
    public function imageAspectRatio(string $ratio): self
    {
        $this->aspectRatio = self::ratio($ratio);

        return $this->image();
    }

    public function minFiles(int $count): self
    {
        $this->minFiles = $count;

        return $this;
    }

    public function maxFiles(int $count): self
    {
        $this->maxFiles = $count;

        return $this;
    }

    /** How many files the browser uploads at once. */
    public function maxParallelUploads(int $count): self
    {
        $this->maxParallelUploads = $count;

        return $this;
    }

    public function reorderable(): self
    {
        $this->isReorderable = true;

        return $this;
    }

    /** Leaves out the buttons beside a file's handle that move it up and down. */
    public function withoutReorderingButtons(): self
    {
        $this->hasReorderingButtons = false;

        return $this;
    }

    /** Puts a new file at the end of the list rather than at its start. */
    public function appendFiles(): self
    {
        $this->appendsFiles = true;

        return $this;
    }

    /** Offers a link that downloads each stored file, to a user who may view the record. */
    public function downloadable(): self
    {
        $this->isDownloadable = true;

        return $this;
    }

    /** Opens an image, a PDF, audio or video over the page. The server tells them apart by the first bytes of each stored file. */
    public function openable(): self
    {
        $this->isOpenable = true;

        return $this;
    }

    public function withoutPreviews(): self
    {
        $this->hasPreviews = false;

        return $this;
    }

    /** Takes the button that removes a file away. */
    public function withoutDeleting(): self
    {
        $this->isDeletable = false;

        return $this;
    }

    public function withoutPasting(): self
    {
        $this->takesPaste = false;

        return $this;
    }

    /** Leaves the files on the disk when their record is deleted. */
    public function withoutDeletingFilesWithRecord(): self
    {
        $this->keepsFilesOfDeletedRecord = true;

        return $this;
    }

    public function panelLayout(PanelLayout $layout): self
    {
        $this->layout = $layout;

        return $this;
    }

    /**
     * Keeps the names that the files had on the user's computer, which the field shows and downloads them under. A field of
     * one file needs a text column, and a list needs one that the model casts to an array. No request writes the column.
     *
     * @param  Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public function storeFileNamesIn(Column $column): self
    {
        $this->names = $column;

        return $this;
    }

    /**
     * Names the stored file, in a random directory of its own. It gets the name that the user's computer gave, which they
     * may have written themselves.
     *
     * @param  Closure(string): string  $name
     */
    public function fileNameUsing(Closure $name): self
    {
        $this->fileName = $name;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        if (is_array($value)) {
            $paths = array_filter($value, is_string(...));

            return count($paths) === count($value) ? array_values(array_unique($paths)) : $value;
        }

        return $value === '' || $value === null ? $this->blank() : $value;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        $paths = self::paths($value);

        return $this->isList() ? $paths : $paths[0] ?? null;
    }

    /** @internal */
    public function blank(): mixed
    {
        return $this->isList() ? [] : null;
    }

    /** @internal */
    public function validationRules(): array
    {
        return $this->isList() ? [
            'array',
            'list',
            ...($this->minFiles === null ? [] : ["min:{$this->minFiles}"]),
            ...($this->maxFiles === null ? [] : ["max:{$this->maxFiles}"]),
        ] : ['string'];
    }

    /**
     * The rules of each file, by its content.
     *
     * @internal
     *
     * @return list<string|Closure>
     */
    public function fileRules(): array
    {
        return [
            ...($this->isImage ? ['image'] : []),
            ...($this->acceptedFileTypes === [] ? [] : [(new AcceptedTypes($this->acceptedFileTypes))(...)]),
            ...($this->minSize === null ? [] : ["min:{$this->minSize}"]),
            ...($this->maxSize === null ? [] : ["max:{$this->maxSize}"]),
            ...($this->dimensions === null && $this->aspectRatio === null ? [] : [$this->hasShape(...)]),
        ];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $flag = fn (bool $isSet): bool|Absent => $isSet ?: Absent::Property;

        return new Schema(
            $this->base(),
            acceptedFileTypes: $this->acceptedFileTypes ?: Absent::Property,
            appendFiles: $flag($this->appendsFiles),
            automaticallyCropTo: $this->cropTo ?? Absent::Property,
            automaticallyResizeToWidth: $this->resizeTo ?? Absent::Property,
            avatar: $flag($this->isAvatar),
            circleCropper: $flag($this->hasCircleCropper),
            downloadable: $flag($this->isDownloadable),
            fileNamesField: $this->names?->name() ?? Absent::Property,
            image: $flag($this->isImage),
            imageAspectRatio: $this->aspectRatio ?? Absent::Property,
            imageDimensions: $this->dimensions ?? Absent::Property,
            imageEditor: $flag($this->hasImageEditor),
            imageEditorAspectRatios: $this->editorAspectRatios ?: Absent::Property,
            maxFiles: $this->maxFiles ?? Absent::Property,
            maxParallelUploads: $this->maxParallelUploads ?? Absent::Property,
            maxSize: $this->maxSize ?? Absent::Property,
            minFiles: $this->minFiles ?? Absent::Property,
            minSize: $this->minSize ?? Absent::Property,
            multiple: $flag($this->isList()),
            openable: $flag($this->isOpenable),
            panelLayout: $this->layout ?? Absent::Property,
            reorderable: $flag($this->isReorderable),
            withoutDeleting: $flag(! $this->isDeletable),
            withoutPasting: $flag(! $this->takesPaste),
            withoutPreviews: $flag(! $this->hasPreviews),
            withoutReorderingButtons: $flag(! $this->hasReorderingButtons),
        );
    }

    /** @internal */
    public function problems(): array
    {
        $counts = [$this->minFiles, $this->maxFiles, $this->maxParallelUploads, $this->minSize, $this->maxSize, $this->resizeTo];
        $isForLists = $this->minFiles !== null || $this->maxFiles !== null || $this->isReorderable || $this->appendsFiles;
        $namesKind = $this->names === null ? null : ValueKind::ofCast($this->names->cast() ?? 'string');

        return array_keys(array_filter([
            'takes a count or a size under one.' => array_any($counts, fn (?int $count): bool => $count !== null && $count < 1),
            'sets how a list works, and its column holds one file: cast the column to an array.' => $isForLists && ! $this->isList(),
            'is an avatar(), which is one image, and its column holds a list.' => $this->isAvatar && $this->isList(),
            'keeps its files in an encrypted column, where no other record\'s use of a file can be looked up.' => Str::startsWith((string) $this->cast(), 'encrypted'),
            'keeps its files\' names in a column of another model.' => $this->names !== null && $this->names->model() !== $this->column->model(),
            'keeps the names of a list in a column of one text: cast it to an array.' => $this->isList() && $this->names !== null && $namesKind !== ValueKind::Json,
            'keeps the name of one file in a column of a list.' => ! $this->isList() && $this->names !== null && $namesKind === ValueKind::Json,
            (string) $this->storage()->problem() => $this->storage()->problem() !== null,
        ]));
    }

    /** @internal */
    public function storage(): FileStorage
    {
        return $this->storage ?? new FileStorage;
    }

    /** @internal */
    public function directoryOfFiles(): string
    {
        return $this->directory;
    }

    /** @internal */
    public function isList(): bool
    {
        return $this->kind() === ValueKind::Json;
    }

    /**
     * What `fileNameUsing()` gives, if the field has one.
     *
     * @internal
     */
    public function nameFor(string $name): ?string
    {
        return $this->fileName === null ? null : ($this->fileName)($name);
    }

    public function takesFiles(): bool
    {
        return true;
    }

    public function filesIn(mixed $value): array
    {
        return self::paths($value);
    }

    public function withFiles(mixed $value, array $paths): mixed
    {
        $kept = array_values(array_unique(array_filter(array_map(fn (string $file): ?string => $paths[$file] ?? null, self::paths($value)), is_string(...))));

        return $this->isList() ? $kept : $kept[0] ?? null;
    }

    /**
     * The paths that a value of the column holds.
     *
     * @internal
     *
     * @return list<string>
     */
    public static function paths(mixed $value): array
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;

        return array_values(array_filter(is_array($value) ? $value : [$value], fn (mixed $path): bool => is_string($path) && $path !== ''));
    }

    private function hasShape(string $attribute, mixed $file, Closure $fail): void
    {
        assert($file instanceof File || $file instanceof UploadedFile);
        [$width, $height] = $file->dimensions() ?? [0, 0];
        if (! is_int($width) || ! is_int($height) || $width === 0 || $height === 0) {
            $fail(Catalog::current()->message('validation.image'));

            return;
        }
        $bounds = $this->dimensions ?? new ImageDimensions;
        $refuse = fn (string $bound, int $pixels) => $fail(Catalog::current()->message("validation.dimensions.{$bound}", ['pixels' => $pixels]));
        match (true) {
            is_int($bounds->minWidth) && $width < $bounds->minWidth => $refuse('min_width', $bounds->minWidth),
            is_int($bounds->maxWidth) && $width > $bounds->maxWidth => $refuse('max_width', $bounds->maxWidth),
            is_int($bounds->minHeight) && $height < $bounds->minHeight => $refuse('min_height', $bounds->minHeight),
            is_int($bounds->maxHeight) && $height > $bounds->maxHeight => $refuse('max_height', $bounds->maxHeight),
            // A pixel of rounding, as Laravel's `dimensions` allows.
            $this->aspectRatio !== null && abs($this->aspectRatio->width / $this->aspectRatio->height - $width / $height) > 1 / (min($width, $height) + 1) => $fail(Catalog::current()->message('validation.dimensions.ratio', ['ratio' => "{$this->aspectRatio->width}:{$this->aspectRatio->height}"])),
            default => null,
        };
    }

    private static function ratio(string $ratio): AspectRatio
    {
        if (preg_match('/^([1-9]\d{0,4}):([1-9]\d{0,4})$/D', $ratio, $sides) !== 1) {
            throw new InvalidArgumentException("The aspect ratio [{$ratio}] isn't a width and a height, such as `16:9`.");
        }

        return new AspectRatio(height: (int) $sides[2], width: (int) $sides[1]);
    }
}
