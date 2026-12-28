<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Schema\Absent;
use Halogen\Schema\LayoutRelationship;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;

/** @internal */
trait EditsRelatedRecord
{
    private ?RelatedRecord $record = null;

    /**
     * Edits the record that this one belongs to, in the fields that the closure gives it:
     *
     *     Group::belongsTo($order->customer, fn (Columns $customer): array => [
     *         TextInput::make($customer->email)->email()->required(),
     *     ])
     *
     * A save writes both in one transaction, and creates the related record where there is none. The policy of its own
     * resource decides who sees and who changes it.
     *
     * @template T of Model
     *
     * @param  Relation<BelongsTo<T, covariant Model>>  $relation
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     */
    public static function belongsTo(Relation $relation, Closure $components): self
    {
        return self::over(RelatedRecord::of($relation, $components));
    }

    /**
     * Edits the one record that belongs to this one, as `belongsTo()` does.
     *
     * @template T of Model
     *
     * @param  Relation<HasOne<T, covariant Model>>  $relation
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     */
    public static function hasOne(Relation $relation, Closure $components): self
    {
        return self::over(RelatedRecord::of($relation, $components));
    }

    /** @internal */
    public static function over(RelatedRecord $record): self
    {
        $layout = new self;
        [$layout->record, $layout->components] = [$record, [$record]];

        return $layout;
    }

    /** @internal */
    public function misuses(): array
    {
        return $this->record !== null && $this->components !== [$this->record]
            ? [class_basename(self::class)." [{$this->record->name()}] holds the fields of its related record alone: put the form's own in another layout, in place of `schema()`."]
            : [];
    }

    private function relationship(): LayoutRelationship|Absent
    {
        return $this->record?->relationship() ?? Absent::Property;
    }
}
