<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormTransformCopy extends WireObject implements FormTransform
{
    protected const array TAGS = ['type' => 'copy'];

    public function __construct(public string $field) {}
}
