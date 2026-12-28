<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\FileStorage;
use Halogen\Files\HoldsFiles;
use Halogen\RichContent\ContentMarkdown;
use Halogen\Schema\Absent;
use Halogen\Schema\MarkdownEditor as Schema;
use Halogen\Schema\MarkdownEditorTool as Tool;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * Markdown with a toolbar and a preview. The column holds the text as the user wrote it, HTML included, so whatever shows
 * it sanitizes it, as the preview does.
 */
final class MarkdownEditor extends Field implements HoldsFiles
{
    use AttachesFiles, SetsHeight, TakesText;

    /** @var list<list<Tool>> */
    private array $toolbar = [
        [Tool::Bold, Tool::Italic, Tool::Strike, Tool::Link],
        [Tool::Heading],
        [Tool::Blockquote, Tool::CodeBlock, Tool::BulletList, Tool::OrderedList],
        [Tool::Table],
        [Tool::Undo, Tool::Redo],
    ];

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string $markdown): self
    {
        return $this->setDefault($markdown);
    }

    /**
     * The toolbar's groups of tools. `MarkdownEditorTool::AttachFiles` lets the user attach images, whose public URLs the
     * text keeps.
     *
     * @param  list<list<Tool>>  $groups
     */
    public function toolbarButtons(array $groups): self
    {
        $this->toolbar = $groups;

        return $this;
    }

    public function withoutToolbarButtons(Tool $tool, Tool ...$others): self
    {
        $toolbar = [];
        foreach ($this->toolbar as $group) {
            $toolbar[] = array_values(array_filter($group, fn (Tool $one): bool => $one !== $tool && ! in_array($one, $others, true)));
        }
        $this->toolbar = array_values(array_filter($toolbar, fn (array $group): bool => $group !== []));

        return $this;
    }

    public function accepts(): array
    {
        return $this->isTranslatable ? [ValueKind::Json] : [ValueKind::Text];
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', ...$this->lengthRules(isNumber: false)];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }

    public function storage(): FileStorage
    {
        return $this->storage ?? new FileStorage('public');
    }

    public function takesFiles(): bool
    {
        return in_array(Tool::AttachFiles, array_merge([], ...$this->toolbar), true);
    }

    public function filesIn(mixed $value): array
    {
        return is_string($value) && $this->takesFiles() ? array_values(array_unique(ContentMarkdown::attachments($value, $this->urlBase()))) : [];
    }

    public function withFiles(mixed $value, array $paths): mixed
    {
        if (! is_string($value) || ! $this->takesFiles()) {
            return $value;
        }
        $urls = array_map(
            fn (string $file): ?string => isset($paths[$file]) ? $this->storage()->disk()->url($paths[$file]) : null,
            ContentMarkdown::attachments($value, $this->urlBase()),
        );

        return ContentMarkdown::replace($value, $urls);
    }

    /** @internal */
    public function problems(): array
    {
        return [...$this->patternProblems(), ...$this->translationProblems(), ...array_keys(array_filter([
            ...$this->heightProblems(),
            ...($this->takesFiles() ? $this->attachmentProblems() : []),
            'attaches files that the text names by their URL, and its disk is private: name a public one with `fileAttachmentsDisk()`.' => $this->takesFiles()
                && $this->storage()->problem() === null && ! $this->storage()->isPublic(),
        ]))];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $takesFiles = $this->takesFiles();

        return new Schema(
            $this->base(),
            $this->toolbar,
            fileAttachmentsAcceptedFileTypes: $takesFiles ? $this->acceptedFileTypes : Absent::Property,
            fileAttachmentsMaxSize: $takesFiles ? $this->maxFileSize : Absent::Property,
            maxHeight: $this->maxHeight ?? Absent::Property,
            maxLength: $this->maxLength ?? Absent::Property,
            minHeight: $this->minHeight ?? Absent::Property,
            minLength: $this->minLength ?? Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
        );
    }

    protected function isScalar(mixed $value): bool
    {
        return is_string($value);
    }

    private function urlBase(): string
    {
        return Str::chopEnd($this->storage()->disk()->url('_'), '_');
    }
}
