<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Schema\Component;
use Illuminate\Database\Eloquent\Model;

/**
 * The form of a list's items, or of a builder's blocks of one type.
 *
 * @internal
 */
final class ItemForm
{
    /** @var list<Field> Those that the user sees. */
    public private(set) array $fields;

    /** @var list<string>|null */
    private ?array $readsAround = null;

    /**
     * @param  class-string<Model|Input>  $class  What an item's fields name their columns of.
     * @param  string|null  $block  The type of the blocks.
     * @param  string|null  $key  What an item holds its record's key under, beside its fields.
     * @param  bool  $isOne  Whether the field holds one record in place of a list.
     */
    public function __construct(
        public readonly Form $form,
        public readonly string $class,
        public readonly ?string $block = null,
        public readonly ?string $key = null,
        public readonly bool $isOne = false,
    ) {
        $this->fields = $form->fields;
    }

    /** @param list<Field> $fields */
    public function narrow(array $fields): void
    {
        $this->fields = $fields;
    }

    /**
     * What the options of the item, or of an item in it, read of a form around, by the name that they read it with.
     *
     * @param  array<string, mixed>  $values  Those of the form around, with what it reads of the ones further out.
     * @return array<string, mixed>
     */
    public function around(array $values): array
    {
        $this->readsAround ??= array_values(array_unique(self::readsAround($this->form->fields)));

        return array_combine(
            array_map(fn (string $name): string => FieldValue::OUTER.$name, $this->readsAround),
            array_map(fn (string $name): mixed => $values[$name] ?? null, $this->readsAround),
        );
    }

    /**
     * @param  list<Field>  $fields
     * @return list<string> As the form around the fields names them.
     */
    private static function readsAround(array $fields): array
    {
        $names = array_merge([], ...array_map(fn (Field $field): array => match (true) {
            $field instanceof Select => $field->parentsOfOptions(),
            $field instanceof ListField => array_merge([], ...array_map(fn (self $item): array => self::readsAround($item->form->fields), $field->itemForms())),
            default => [],
        }, $fields));

        return array_map(fn (string $name): string => substr($name, strlen(FieldValue::OUTER)), array_values(array_filter($names, fn (string $name): bool => str_starts_with($name, FieldValue::OUTER))));
    }

    /** @return list<Component> */
    public function draw(): array
    {
        return $this->form->draw(new ShownForm($this->fields, fn (): bool => true));
    }

    /** Where the declaration of an item's field is, as in `sections.story.` of `sections.story.post_id`. */
    public function schemaPath(string $list): string
    {
        return $this->block === null ? "{$list}." : "{$list}.{$this->block}.";
    }

    /** Where an item's values are, as in `sections.1.data.` of `sections.1.data.post_id`. */
    public function path(string $list, int|string $index): string
    {
        return match (true) {
            $this->isOne => "{$list}.",
            $this->block === null => "{$list}.{$index}.",
            default => "{$list}.{$index}.data.",
        };
    }

    /**
     * @param  array<array-key, mixed>  $item
     * @return array<string, mixed> The values of the item's fields.
     */
    public function values(array $item): array
    {
        $values = $this->block === null ? $item : $item['data'] ?? [];

        /** @var array<string, mixed> */
        return is_array($values) ? $values : [];
    }

    /**
     * The item with these values alone.
     *
     * @param  array<array-key, mixed>  $item
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function with(array $item, array $values): array
    {
        return match (true) {
            $this->block !== null => ['type' => $this->block, 'data' => $values],
            $this->key !== null && isset($item[$this->key]) => [$this->key => $item[$this->key], ...$values],
            default => $values,
        };
    }
}
