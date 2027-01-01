<?php

declare(strict_types=1);

namespace Halogen\Signature;

enum SigningMethod: string
{
    case Drawn = 'drawn';

    /** The signer had their name stand as the signature. */
    case Typed = 'typed';
}
