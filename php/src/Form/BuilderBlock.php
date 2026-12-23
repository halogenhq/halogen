<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\BuilderBlock as Schema;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Support\Name;
use Halogen\Support\Responsive;

/**
 * A type of block that a builder offers.
 *
 * @template TItem of Input
 */
final class BuilderBlock
{
    private ?string $label = null;

    private Icon|CustomIcon|null $icon = null;

    private ?string $group = null;

    /** @internal */
    public private(set) ?int $maxItems = null;

    /** @var int|array<string, int> */
    private int|array $columns = 1;

    private ?ItemForm $form = null;

    /**
     * @param  class-string<TItem>  $class
     * @param  Closure(Columns<TItem>): list<Field|FormComponent>  $components
     */
    private function __construct(public readonly string $name, private readonly string $class, private readonly Closure $components) {}

    /**
     * Takes the name that each block stores as its type, and the class whose promoted properties hold its fields' values,
     * as `BuilderBlock::make('quote', Quote::class, fn (Columns $quote): array => [Textarea::make($quote->text)])` does.
     *
     * @template T of Input
     *
     * @param  class-string<T>  $class
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     * @return self<T>
     */
    public static function make(string $name, string $class, Closure $components): self
    {
        return new self($name, $class, $components);
    }

    /** @return $this */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** @return $this */
    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * The heading that the picker lists the block under.
     *
     * @return $this
     */
    public function group(string $group): self
    {
        $this->group = $group;

        return $this;
    }

    /**
     * The most blocks of this type that the list takes.
     *
     * @return $this
     */
    public function maxItems(int $count): self
    {
        $this->maxItems = $count;

        return $this;
    }

    /**
     * How many columns the block lays its fields out in, by its own size.
     *
     * @param  int|array<string, int>  $columns
     * @return $this
     */
    public function columns(int|array $columns): self
    {
        $this->columns = $columns;

        return $this;
    }

    /** @internal */
    public function resolvedLabel(): string
    {
        return $this->label ?? Words::text((new Name($this->name))->label());
    }

    /** @internal */
    public function form(): ItemForm
    {
        return $this->form ??= new ItemForm(Form::make(($this->components)(new Columns($this->class))), $this->class, block: $this->name);
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->form()->draw(),
            is_int($this->columns) ? Responsive::columns($this->columns) : Responsive::counts($this->columns),
            $this->resolvedLabel(),
            $this->name,
            group: $this->group ?? Absent::Property,
            icon: $this->icon ?? Absent::Property,
            maxItems: $this->maxItems ?? Absent::Property,
        );
    }
}
