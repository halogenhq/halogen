<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum FileViewer: string
{
    case Image = 'image';
    case Pdf = 'pdf';
    case Audio = 'audio';
    case Video = 'video';
}
