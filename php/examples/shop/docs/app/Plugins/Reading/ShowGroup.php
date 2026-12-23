<?php

declare(strict_types=1);

namespace Docs\Plugins\Reading;

// #region extending/build-a-plugin/reference-2
final class ShowGroup
{
    public function __invoke(CatalogLinks $links): string
    {
        return $links->group ?? '';
    }
}
// #endregion extending/build-a-plugin/reference-2
