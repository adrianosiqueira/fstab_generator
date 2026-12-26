# FSTAB Generator

It is a command line application to generate a fstab content. It is intended to be used after a linux distro intallation when you have more than one storage device that must be mounted by fstab. It works crossing the information from the original fstab with the information provided by the blkid command. All devices other than the root will be mounted at the ``/mnt/<device_label>`` location. It auto detects the presence of the ``/swapfile``. And it is compatible with ``/boot/efi`` partition.

**WARNING:** The storages must have a label and the label must not have white spaces.

# Usage

Generate a file containing the blkid information:

``sudo blkid > /tmp/blkid.txt``

Then execute the app as root providing both the fstab and the blkid file:

``sudo ./fstab_generator <path_to_fstab> <path_to_blkid>``

In this example it would be like that:

``sudo ./fstab_generator /etc/fstab /tmp/blkid.txt``

**WARNING:** The content of the fstab will be replaced, so make sure to backup it first.
