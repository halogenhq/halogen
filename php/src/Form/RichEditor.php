<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\FileStorage;
use Halogen\Files\FileVisibility;
use Halogen\Files\HoldsFiles;
use Halogen\RichContent\ContentDocument;
use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\ContentRules;
use Halogen\RichContent\CustomBlock;
use Halogen\RichContent\RichContentExtension;
use Halogen\RichContent\TextColor;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\MergeTag;
use Halogen\Schema\RichEditor as Schema;
use Halogen\Schema\RichEditorBlock;
use Halogen\Schema\RichEditorTool as Tool;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/**
 * Rich text. A text column holds it in HTML, and one that the model casts to an array in TipTap's JSON document. A save
 * keeps only what the editor itself writes, so no script or unsafe link reaches the column. `RichContentRenderer` shows
 * it on the application's own pages.
 */
final class RichEditor extends Field implements HoldsFiles
{
    use AttachesFiles, SetsHeight, TakesNull;

    /** @var list<list<Tool|ToolbarButtonGroup>> */
    private array $toolbar = [
        [Tool::Bold, Tool::Italic, Tool::Underline, Tool::Strike, Tool::Subscript, Tool::Superscript, Tool::Link],
        [Tool::H2, Tool::H3],
        [Tool::AlignStart, Tool::AlignCenter, Tool::AlignEnd],
        [Tool::Blockquote, Tool::CodeBlock, Tool::BulletList, Tool::OrderedList],
        [Tool::AttachFiles],
        [Tool::Undo, Tool::Redo],
    ];

    /** @var array<string, list<Tool>> */
    private array $floatingToolbars = [];

    /** @var list<TextColor>|null */
    private ?array $textColors = null;

    private ?int $minLength = null;

    private ?int $maxLength = null;

    private bool $hasStickyToolbar = true;

    private bool $hasResizableImages = false;

    private bool $isCollaborative = false;

    /** @var list<string> */
    private array $linkProtocols = [];

    /** @var list<class-string<CustomBlock>> */
    private array $customBlocks = [];

    /** @var list<RichContentExtension> */
    private array $extensions = [];

    /** @var array<string, string> */
    private array $mergeTags = [];

    /** @internal */
    public private(set) ?OfferedRecords $mentioned = null;

    /** @param Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * What the create page starts with.
     *
     * @param  string|array<array-key, mixed>  $content
     */
    public function default(string|array $content): self
    {
        return $this->setDefault($content);
    }

    /**
     * The toolbar's groups of tools, where a `ToolbarButtonGroup` is a dropdown of its own.
     *
     * @param  list<list<Tool|ToolbarButtonGroup>>  $groups
     */
    public function toolbarButtons(array $groups): self
    {
        $this->toolbar = $groups;

        return $this;
    }

    public function withoutToolbarButtons(Tool $tool, Tool ...$others): self
    {
        $removed = array_values([$tool, ...$others]);
        $this->toolbar = array_values(array_filter(array_map(fn (array $group): array => array_values(array_filter(array_map(
            fn (Tool|ToolbarButtonGroup $item): Tool|ToolbarButtonGroup|null => $item instanceof ToolbarButtonGroup ? $item->without($removed) : (in_array($item, $removed, true) ? null : $item),
            $group,
        ))), $this->toolbar)));

        return $this;
    }

    /** Shows tools beside the cursor while it's in such a node. */
    public function floatingToolbar(RichEditorNode $node, Tool $tool, Tool ...$others): self
    {
        $this->floatingToolbars[$node->value] = array_values([$tool, ...$others]);

        return $this;
    }

    /** The colors that the text color tool offers, in place of its own eight. */
    public function textColors(TextColor $color, TextColor ...$others): self
    {
        $this->textColors = array_values([$color, ...$others]);

        return $this;
    }

    /** Leaves the toolbar at the top of the editor as the page scrolls. */
    public function withoutStickyToolbar(): self
    {
        $this->hasStickyToolbar = false;

        return $this;
    }

    /** Takes at least this many characters of text, where the editor isn't empty. */
    public function minLength(int $length): self
    {
        $this->minLength = $length;

        return $this;
    }

    /**
     * Takes at most this many characters of text. The markup, the images and the line ends don't count. The editor takes
     * a longer text and the save refuses it, so show the count with `belowContent(Slot::characterCount())`.
     */
    public function maxLength(int $length): self
    {
        $this->maxLength = $length;

        return $this;
    }

    public function resizableImages(): self
    {
        $this->hasResizableImages = true;

        return $this;
    }

    /** Makes the editor one document per record, which all who may edit the record write together. */
    public function collaborative(): self
    {
        $this->isCollaborative = true;

        return $this;
    }

    /** @internal */
    public function isShared(): bool
    {
        return $this->isCollaborative;
    }

    /** The schemes that a link may have beside `http`, `https`, `mailto` and `tel`, as in `linkProtocols('webcal')`. */
    public function linkProtocols(string $scheme, string ...$others): self
    {
        $this->linkProtocols = array_values([$scheme, ...$others]);

        return $this;
    }

    /**
     * The blocks that `RichEditorTool::CustomBlocks` inserts.
     *
     * @param  class-string<CustomBlock>  $block
     * @param  class-string<CustomBlock>  ...$others
     */
    public function customBlocks(string $block, string ...$others): self
    {
        $this->customBlocks = array_values([...$this->customBlocks, $block, ...$others]);

        return $this;
    }

    /** Keeps what a TipTap extension writes, which the panel's JavaScript registers under the same name. */
    public function extensions(RichContentExtension $extension, RichContentExtension ...$others): self
    {
        $this->extensions = array_values([...$this->extensions, $extension, ...$others]);

        return $this;
    }

    /**
     * Mentions a record after an `@`, by its title, among those that the user lists in the model's own resource:
     *
     *     ->mentions(User::class, fn (Columns $user) => $user->name)
     *
     * @template TRelated of Model
     *
     * @param  class-string<TRelated>  $model
     * @param  Closure(Columns<TRelated>): Column<TRelated, mixed>  $title
     * @param  (Closure(Columns<TRelated>): list<Column<TRelated, mixed>>)|null  $searchable  The columns to search in place of the title.
     */
    public function mentions(string $model, Closure $title, ?Closure $searchable = null): self
    {
        $columns = new Columns($model);
        $settings = new OptionSettings;
        $settings->searched = $searchable === null ? [] : $searchable($columns);
        $this->mentioned = new OfferedRecords($model, (new $model)->getKeyName(), $title($columns)->name(), $settings);

        return $this;
    }

    /**
     * What the user inserts after `{{`, each tag's label by its name. The renderer puts a value in its place.
     *
     * @param  array<string, string>  $tags
     */
    public function mergeTags(array $tags): self
    {
        $this->mergeTags = $tags;

        return $this;
    }

    /** Whether anyone with an image's URL reads it, in place of what the disk's configuration says. */
    public function fileAttachmentsVisibility(FileVisibility $visibility): self
    {
        $this->storage = $this->storage()->visible($visibility);

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        if ($this->isDocument()) {
            $document = is_array($value) ? (new ContentDocument($this->contentRules()))->sanitize($value) : $value;

            return is_array($document) && ContentDocument::isBlank($document) ? null : $document;
        }
        $html = is_string($value) ? (new ContentHtml($this->contentRules()))->sanitize($value) : $value;

        return is_string($html) && ContentHtml::isBlank($html) ? null : $html;
    }

    /**
     * What the record holds, for content that came back as the form showed it: a save cleans only what somebody changed.
     *
     * @internal
     */
    public function kept(mixed $sent, mixed $stored): mixed
    {
        return $this->clean($stored) === $sent ? $stored : $sent;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return $value instanceof Arrayable ? $value->toArray() : $value;
    }

    /** @internal */
    public function encode(mixed $value): mixed
    {
        return is_array($value) ? self::withConfigs($value) : $value;
    }

    /** @internal */
    public function blank(): mixed
    {
        return match (true) {
            $this->isNullable => null,
            $this->isDocument() => ['type' => 'doc', 'content' => []],
            default => '',
        };
    }

    /** @internal */
    public function validationRules(): array
    {
        $bounds = array_filter(['min' => $this->minLength, 'max' => $this->maxLength], is_int(...));

        return [$this->isDocument() ? 'array' : 'string', ...($bounds === [] ? [] : [function (string $attribute, mixed $value, Closure $fail) use ($bounds): void {
            $kept = $this->clean($value);
            if ($kept === null) {
                return;
            }
            $length = is_array($kept) ? ContentDocument::length($kept) : ContentHtml::length(is_string($kept) ? $kept : '');
            foreach ($bounds as $rule => $bound) {
                if ($rule === 'min' ? $length < $bound : $length > $bound) {
                    $fail($this->refusal(RuleKind::from($rule), [$rule => $bound], '.string'));
                }
            }
        }])];
    }

    /** @internal */
    public function valueDescription(): ?string
    {
        $limits = match (true) {
            $this->minLength !== null && $this->maxLength !== null => "Between {$this->minLength} and {$this->maxLength}",
            $this->minLength !== null => "At least {$this->minLength}",
            $this->maxLength !== null => "At most {$this->maxLength}",
            default => null,
        };

        return $limits === null ? null : "{$limits} characters of text, without the markup.";
    }

    public function storage(): FileStorage
    {
        return $this->storage ?? new FileStorage;
    }

    // An image pasted into the text attaches too, whatever the toolbar offers.
    public function takesFiles(): bool
    {
        return true;
    }

    public function filesIn(mixed $value): array
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;

        return is_string($value) ? ContentHtml::attachments($value) : ContentDocument::attachments($value);
    }

    public function withFiles(mixed $value, array $paths): mixed
    {
        // The page shows a private image through a URL of its own, which expires.
        $place = fn (string $file, ?string $url): ?array => ! isset($paths[$file]) ? null
            : [$paths[$file], $this->storage()->isPublic() ? $this->storage()->disk()->url($paths[$file]) : null];

        return match (true) {
            is_string($value) => ContentHtml::attach($value, $place),
            is_array($value) => ContentDocument::attach($value, $place),
            default => $value,
        };
    }

    /** @internal */
    public function contentRules(): ContentRules
    {
        return new ContentRules(
            blocks: $this->blocksById(),
            hasMentions: $this->mentioned !== null,
            mergeTags: array_map(strval(...), array_keys($this->mergeTags)),
            colors: array_map(fn (TextColor $color): string => $color->name, $this->colors()),
            schemes: $this->linkProtocols,
            extensions: $this->extensions,
        );
    }

    /** @internal */
    public function problems(): array
    {
        $ids = array_map(fn (string $block): string => $block::id(), $this->customBlocks);
        $names = array_map(fn (RichContentExtension $extension): string => $extension->name, $this->extensions);

        return [
            ...array_values(array_filter([
                ...array_map(ContentRules::schemeProblem(...), $this->linkProtocols),
                ...array_map(fn (TextColor $color): ?string => $color->problem(), $this->colors()),
                ...array_map(fn (RichContentExtension $extension): ?string => $extension->problem(), $this->extensions),
            ])),
            ...array_keys(array_filter([
                ...$this->heightProblems(),
                ...$this->attachmentProblems(),
                'has two custom blocks ['.implode('], [', array_unique(array_diff_key($ids, array_unique($ids)))).'], which the content couldn\'t tell apart.' => count(array_unique($ids)) < count($ids),
                'has the extension ['.implode('], [', array_unique(array_diff_key($names, array_unique($names)))).'] twice.' => count(array_unique($names)) < count($names),
                'has a merge tag without a name.' => array_key_exists('', $this->mergeTags),
            ])),
        ];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $colors = array_map(fn (TextColor $color) => $color->toSchema(), $this->colors());

        return new Schema(
            $this->base(),
            $this->acceptedFileTypes,
            array_map(fn (array $group): array => array_map(fn (Tool|ToolbarButtonGroup $item) => $item instanceof ToolbarButtonGroup ? $item->toSchema() : $item, $group), $this->toolbar),
            collaborative: $this->isCollaborative ?: Absent::Property,
            customBlocks: array_map(fn (string $block): RichEditorBlock => new RichEditorBlock($block::id(), $block::label(), icon: $block::icon() ?? Absent::Property), $this->customBlocks) ?: Absent::Property,
            extensions: array_map(fn (RichContentExtension $extension): string => $extension->name, $this->extensions) ?: Absent::Property,
            fileAttachmentsMaxSize: $this->maxFileSize,
            floatingToolbars: $this->floatingToolbars === [] ? Absent::Property : new Map($this->floatingToolbars),
            json: $this->isDocument() ?: Absent::Property,
            linkProtocols: $this->linkProtocols ?: Absent::Property,
            maxHeight: $this->maxHeight ?? Absent::Property,
            maxLength: $this->maxLength ?? Absent::Property,
            mentions: $this->mentioned !== null ?: Absent::Property,
            mergeTags: array_map(fn (string $label, string|int $name): MergeTag => new MergeTag($label, (string) $name), array_values($this->mergeTags), array_keys($this->mergeTags)) ?: Absent::Property,
            minHeight: $this->minHeight ?? Absent::Property,
            minLength: $this->minLength ?? Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            resizableImages: $this->hasResizableImages ?: Absent::Property,
            textColors: $colors ?: Absent::Property,
            withoutStickyToolbar: $this->hasStickyToolbar ? Absent::Property : true,
        );
    }

    /** @return array<string, class-string<CustomBlock>> */
    private function blocksById(): array
    {
        return array_combine(array_map(fn (string $block): string => $block::id(), $this->customBlocks), $this->customBlocks);
    }

    /** @internal Whether a toolbar has the tool. */
    public function offers(Tool $tool): bool
    {
        return in_array($tool, array_merge(
            [],
            ...array_values($this->floatingToolbars),
            ...array_map(fn (Tool|ToolbarButtonGroup $item): array => $item instanceof ToolbarButtonGroup ? $item->tools : [$item], array_merge([], ...$this->toolbar)),
        ), true);
    }

    /** @return list<TextColor> */
    private function colors(): array
    {
        return $this->offers(Tool::TextColor) ? $this->textColors ?? TextColor::defaults() : [];
    }

    private function isDocument(): bool
    {
        return $this->kind() === ValueKind::Json;
    }

    /**
     * A block whose config is empty holds an object, which PHP would write as a list.
     *
     * @param  array<array-key, mixed>  $node
     * @return array<array-key, mixed>
     */
    private static function withConfigs(array $node): array
    {
        if (($node['type'] ?? null) === 'customBlock' && is_array($node['attrs'] ?? null) && ($node['attrs']['config'] ?? null) === []) {
            $node['attrs']['config'] = (object) [];
        }
        if (is_array($node['content'] ?? null)) {
            $node['content'] = array_map(fn (mixed $child): mixed => is_array($child) ? self::withConfigs($child) : $child, $node['content']);
        }

        return $node;
    }
}
