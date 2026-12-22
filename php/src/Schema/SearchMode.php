<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum SearchMode: string
{
    case Contains = 'contains';
    case Trigram = 'trigram';
    case FullText = 'fullText';
    case Engine = 'engine';
}
