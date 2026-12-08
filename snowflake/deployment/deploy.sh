docker build -f Dockerfile -t id-generator ..
minikube image load id-generator:latest
kubectl apply -f zookeeper-deployment.yaml
kubectl apply -f zookeeper-service.yaml 

kubectl apply -f rust-deployment.yaml
kubectl apply -f rust-service.yaml 