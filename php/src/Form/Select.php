<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class Select extends Field
{
    /** @param RelatedColumn<BelongsTo<covariant Model, covariant Model>, string> $title */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }
}
