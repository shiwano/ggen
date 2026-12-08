<?php

declare(strict_types=1);

namespace GGen\Tests;

use PHPUnit\Framework\TestCase;

final class ReadmeTest extends TestCase
{
    public function testThePhpExamplesOfTheReadmesParse(): void
    {
        foreach (['README.md', 'clients/php/README.md'] as $readme) {
            preg_match_all('/^```php\n(.*?)^```$/ms', (string) file_get_contents(Support::root() . "/{$readme}"), $blocks);
            self::assertNotEmpty($blocks[1], $readme);
            foreach ($blocks[1] as $block) {
                token_get_all("<?php\n{$block}", TOKEN_PARSE);
            }
        }
    }
}
