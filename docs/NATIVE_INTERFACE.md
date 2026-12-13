# Native interface status

Native methods are rejected. Current invokestatic resolution accepts only
ordinary supported methods in the same class. A future binding table must
match owner, method and descriptor, validate arguments and check hardware
permissions before dispatch. No host function addresses are guest values.
