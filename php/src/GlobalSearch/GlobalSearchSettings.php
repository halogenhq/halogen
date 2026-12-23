<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Halogen\Action\KeyBinding;

/** @internal */
final class GlobalSearchSettings
{
    public bool $isDisabled = false;

    public bool $splitsTerms = true;

    public int $debounce = 500;

    /** @var list<KeyBinding> */
    public array $keyBindings = [];

    /** @var list<class-string<GlobalSearchProvider>> */
    public array $providers = [];
}
