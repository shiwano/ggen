<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Caption as JSON. */
final class Caption extends Output
{
    /** The parsed contents of the file. */
    public function read(): CaptionContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not caption");
        }

        return new CaptionContent(Json::string($content, 'text'));
    }
}
