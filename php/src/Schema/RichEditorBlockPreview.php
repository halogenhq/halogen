<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RichEditorBlockPreview extends WireObject
{
    /** @param  Map<mixed>  $config */
    public function __construct(
        public Map $config,
        public string $preview,
    ) {}
}
