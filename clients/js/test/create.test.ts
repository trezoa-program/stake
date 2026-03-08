import test from 'ava';
import { createDefaultTrezoaClient, generateKeyPairSignerWithSol } from './_setup';

test('it creates a keypair', async t => {
    // Given an authority key pair with some TRZ.
    const client = createDefaultTrezoaClient();
    const authority = await generateKeyPairSignerWithSol(client);

    t.true(authority.address.length > 0);
});
