<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class UploadToken extends WireObject
{
    public function __construct(public string $token) {}
}
