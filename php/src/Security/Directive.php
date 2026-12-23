<?php

declare(strict_types=1);

namespace Halogen\Security;

/** A directive of the panel's Content Security Policy that takes sources of the host's. */
enum Directive: string
{
    /** Most browsers ignore it, and run what the panel's own scripts load. */
    case ScriptSrc = 'script-src';

    /** Stylesheets, such as a map's that a component loads. */
    case StyleSrc = 'style-src';

    /** Images, such as avatars or uploads that a CDN serves. */
    case ImgSrc = 'img-src';

    case FontSrc = 'font-src';

    /** What the page's scripts may fetch, such as an API that a component calls. */
    case ConnectSrc = 'connect-src';

    /** Audio and video. */
    case MediaSrc = 'media-src';

    /** The pages that the panel may embed, such as a video player. */
    case FrameSrc = 'frame-src';

    case WorkerSrc = 'worker-src';

    /** The pages that may embed the panel. */
    case FrameAncestors = 'frame-ancestors';
}
