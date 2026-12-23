<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\I18n\Words;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

/**
 * A model whose records a `MorphToSelect` offers.
 *
 * @template TRelated of Model
 */
final class MorphType
{
    /** @use OffersRecords<TRelated> */
    use OffersRecords;

    private ?string $label = null;

    /**
     * @param  class-string<TRelated>  $model
     * @param  Column<TRelated, string>  $title
     */
    private function __construct(private readonly string $model, private readonly Column $title) {}

    /**
     * Takes the model and the column that labels its records, as `MorphType::make(Post::class, fn ($post) => $post->title)` does.
     *
     * @template T of Model
     *
     * @param  class-string<T>  $model
     * @param  Closure(Columns<T>): Column<T, string>  $title
     * @return self<T>
     */
    public static function make(string $model, Closure $title): self
    {
        return new self($model, $title(new Columns($model)));
    }

    /** Replaces the label that the type's morph name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** @internal The value that the type's column holds. */
    public function name(): string
    {
        return (new $this->model)->getMorphClass();
    }

    /** @internal */
    public function resolvedLabel(): string
    {
        return $this->label ?? Words::text((new Name(class_basename($this->name())))->label());
    }

    /** @internal */
    public function offered(): OfferedRecords
    {
        return new OfferedRecords($this->model, (new $this->model)->getKeyName(), $this->title->name(), $this->settings());
    }
}
