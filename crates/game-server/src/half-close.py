
import socket

client = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
client.connect(("0.0.0.0", 8080))

client.sendall(b"Hello from client")

# Close only the sending direction
client.shutdown(socket.SHUT_WR)

print("Client finished sending")

# Still receive the server's response
response = client.recv(1024)
print("Server response:", response)

client.close()
