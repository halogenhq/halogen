<?php

declare(strict_types=1);

namespace Docs\Infolists;

// #region infolists/repeatable-entry/3
use Halogen\Action\Input;

/** An address that a customer ships to, one of the list on their record. */
final readonly class Address implements Input
{
    public function __construct(
        public string $label,
        public string $street,
        public string $city,
        public string $country,
        public bool $primary = false,
    ) {}
}
// #endregion infolists/repeatable-entry/3
