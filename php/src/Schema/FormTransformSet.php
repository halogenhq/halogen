<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormTransformSet extends WireObject implements FormTransform
{
    protected const array TAGS = ['type' => 'set'];

    public function __construct(
        public string $field,
        public string $from,
        public Derive|DeriveTemplate $using,
    ) {}
}
