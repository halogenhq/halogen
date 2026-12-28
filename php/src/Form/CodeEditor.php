<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CodeEditor as Schema;
use Halogen\Schema\Language;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Edits code as text, and a column that the model casts to an array as its JSON. */
final class CodeEditor extends Field
{
    use TakesNull;

    private const int JSON = JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR;

    private ?Language $language = null;

    /** @param Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>|object> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string $code): self
    {
        return $this->setDefault($code);
    }

    /** Colors the code. A write of `Language::Json` takes valid JSON only. */
    public function language(Language $language): self
    {
        $this->language = $language;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            language: $this->language ?? Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return [
            // An empty text is no JSON, and the text `null` would write no value.
            ...($this->holdsJson() && ! $this->isNullable ? ['required', 'not_regex:/^\s*null\s*$/D'] : []),
            'string',
            ...($this->holdsJson() || $this->language === Language::Json ? ['json'] : []),
        ];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable || $this->holdsJson() ? null : '';
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        if (! $this->holdsJson() || $value === null) {
            return $value;
        }
        // PHP's arrays read `{}` as `[]`, so the text comes from what the database holds unless a hook changed the value.
        $stored = $record->getAttributes()[$this->name()] ?? null;
        $isUntouched = is_string($stored) && json_decode($stored, true) === $value;

        return json_encode($isUntouched ? json_decode($stored) : $value, self::JSON);
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        return is_string($value) && $this->holdsJson() ? json_decode($value, flags: JSON_THROW_ON_ERROR) : $value;
    }

    /** @internal */
    public function mayWriteNull(): bool
    {
        return $this->isNullable && parent::mayWriteNull();
    }

    private function holdsJson(): bool
    {
        return $this->kind() === ValueKind::Json;
    }
}
