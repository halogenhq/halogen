<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Autocapitalize: string
{
    case None = 'none';
    case Sentences = 'sentences';
    case Words = 'words';
    case Characters = 'characters';
}
