<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\OptionModals;

/**
 * A component that may open the forms and the table of its related resource.
 *
 * @internal
 */
interface OpensRecords
{
    /**
     * Keeps what the user may open. Without it, the component's schema offers nothing to open.
     *
     * @param  Closure(Field, OfferedRecords): OptionModals  $grant
     */
    public function grant(Closure $grant): void;
}
